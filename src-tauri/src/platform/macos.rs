use super::RunningApp;
use crate::frame::Frame;
use crate::policy::{Bounds, FrontWindow, Page, CHROME, HELIUM};
use crate::watcher::Platform;
use block2::RcBlock;
use image::RgbImage;
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::AnyObject;
use objc2::AnyThread;
use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    kCGNullWindowID, CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo,
    CGPreflightScreenCaptureAccess, CGRequestScreenCaptureAccess, CGWindowListCopyWindowInfo, CGWindowListOption,
};
use objc2_foundation::{NSArray, NSBundle, NSDictionary, NSError, NSNumber, NSString, NSURL};
use objc2_screen_capture_kit::{SCContentFilter, SCScreenshotManager, SCShareableContent, SCStreamConfiguration};
use serde::Deserialize;
use std::collections::HashSet;
use std::ffi::c_void;
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Longest side of a capture. Text stays readable, and it is about as much as vision models use.
const MAX_SIDE: f64 = 1568.0;
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(5);
const PAGE_TIMEOUT: Duration = Duration::from_secs(2);
/// Long enough for someone to answer the macOS prompt.
const PROMPT_TIMEOUT: Duration = Duration::from_secs(120);

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    /// True while any app has a password field focused.
    fn IsSecureEventInputEnabled() -> u8;
}

/// The same question for each supported browser, fixed at compile time.
macro_rules! page_script {
    ($id:literal) => {
        concat!(
            "const w = Application('",
            $id,
            "').windows[0]; const t = w.activeTab;",
            "JSON.stringify({ mode: w.mode(), url: t.url(), title: t.title(), bounds: w.bounds() });"
        )
    };
}

type Info = NSDictionary<NSString, AnyObject>;

pub struct System {
    /// Every app that registers to open web pages, which catches browsers we've never heard of.
    web_apps: HashSet<String>,
    /// The first question to a browser makes macOS ask permission, so it gets longer to answer.
    asked: Mutex<HashSet<String>>,
}

impl System {
    pub fn new() -> Self {
        Self {
            web_apps: autoreleasepool(|_| web_apps()),
            asked: Mutex::default(),
        }
    }

    pub fn running_apps(&self) -> Vec<RunningApp> {
        autoreleasepool(|_| {
            let own_pid = std::process::id() as i32;
            NSWorkspace::sharedWorkspace()
                .runningApplications()
                .iter()
                .filter(|app| {
                    app.activationPolicy() == NSApplicationActivationPolicy::Regular
                        && app.processIdentifier() != own_pid
                })
                .filter_map(|app| {
                    let (id, name) = identity(&app)?;
                    Some(RunningApp {
                        is_browser: self.web_apps.contains(&id),
                        id,
                        name,
                    })
                })
                .collect()
        })
    }

    pub fn can_capture(&self) -> bool {
        CGPreflightScreenCaptureAccess()
    }

    pub fn request_capture(&self) {
        CGRequestScreenCaptureAccess();
    }
}

impl Platform for System {
    fn front_window(&self) -> Option<FrontWindow> {
        autoreleasepool(|_| {
            let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
            let pid = app.processIdentifier();
            if pid == std::process::id() as i32 {
                return None;
            }
            let (app_id, app_name) = identity(&app)?;
            let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
            let list = CGWindowListCopyWindowInfo(options, kCGNullWindowID)?;
            // SAFETY: CFArray is toll-free bridged to NSArray, and this call documents an array of dictionaries.
            let list: &NSArray<Info> = unsafe { &*(&*list as *const _ as *const NSArray<Info>) };

            // The list runs front to back, so the first ordinary window is the active one.
            list.iter().find_map(|info| {
                let is_candidate = number(&info, "kCGWindowOwnerPID")? as i32 == pid
                    && number(&info, "kCGWindowLayer")? == 0.0
                    && number(&info, "kCGWindowAlpha")? > 0.0;
                let rect = info
                    .objectForKey(&NSString::from_str("kCGWindowBounds"))?
                    .downcast::<NSDictionary>()
                    .ok()?;
                // SAFETY: the bounds dictionary has string keys.
                let rect: Retained<Info> = unsafe { Retained::cast_unchecked(rect) };
                let bounds = Bounds {
                    x: number(&rect, "X")?,
                    y: number(&rect, "Y")?,
                    width: number(&rect, "Width")?,
                    height: number(&rect, "Height")?,
                };
                if !is_candidate || bounds.width < 100.0 || bounds.height < 100.0 {
                    return None;
                }
                Some(FrontWindow {
                    is_browser: self.web_apps.contains(&app_id),
                    app_id: app_id.clone(),
                    app_name: app_name.clone(),
                    pid,
                    window_id: number(&info, "kCGWindowNumber")? as u32,
                    title: info
                        .objectForKey(&NSString::from_str("kCGWindowName"))
                        .and_then(|t| t.downcast::<NSString>().ok())
                        .map(|t| t.to_string())
                        .unwrap_or_default(),
                    bounds,
                })
            })
        })
    }

    fn secure_input(&self) -> bool {
        // SAFETY: takes nothing and only reads a flag.
        unsafe { IsSecureEventInputEnabled() != 0 }
    }

    fn page(&self, window: &FrontWindow) -> Option<Page> {
        let script = match window.app_id.as_str() {
            CHROME => page_script!("com.google.Chrome"),
            HELIUM => page_script!("net.imput.helium"),
            _ => return None,
        };
        let first = self.asked.lock().ok()?.insert(window.app_id.clone());
        let timeout = if first { PROMPT_TIMEOUT } else { PAGE_TIMEOUT };
        parse_page(&run_script(script, timeout)?, window.bounds)
    }

    fn capture(&self, window: &FrontWindow) -> Result<Frame, String> {
        if !self.can_capture() {
            return Err("Screen Recording permission is off".into());
        }
        autoreleasepool(|_| {
            let (send, receive) = channel();
            request_image(window.window_id, window.bounds, send);
            receive
                .recv_timeout(CAPTURE_TIMEOUT)
                .map_err(|_| "macOS took too long to capture the window".to_string())?
        })
    }
}

fn identity(app: &NSRunningApplication) -> Option<(String, String)> {
    Some((app.bundleIdentifier()?.to_string(), app.localizedName()?.to_string()))
}

fn number(info: &Info, key: &str) -> Option<f64> {
    let value = info.objectForKey(&NSString::from_str(key))?;
    Some(value.downcast_ref::<NSNumber>()?.as_f64())
}

fn web_apps() -> HashSet<String> {
    let Some(url) = NSURL::URLWithString(&NSString::from_str("https://example.com")) else {
        return HashSet::new();
    };
    NSWorkspace::sharedWorkspace()
        .URLsForApplicationsToOpenURL(&url)
        .iter()
        .filter_map(|app| Some(NSBundle::bundleWithURL(&app)?.bundleIdentifier()?.to_string()))
        .collect()
}

#[derive(Deserialize)]
struct BrowserWindow {
    mode: String,
    url: String,
    title: String,
    bounds: BrowserBounds,
}

#[derive(Deserialize)]
struct BrowserBounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// The browser's answer only counts if it describes the very window we'd capture.
fn parse_page(json: &str, expected: Bounds) -> Option<Page> {
    let w: BrowserWindow = serde_json::from_str(json).ok()?;
    let near = |a: f64, b: f64| (a - b).abs() <= 2.0;
    let same_window = near(w.bounds.x, expected.x)
        && near(w.bounds.y, expected.y)
        && near(w.bounds.width, expected.width)
        && near(w.bounds.height, expected.height);
    same_window.then_some(Page {
        url: w.url,
        title: w.title,
        private: w.mode != "normal",
    })
}

/// Runs a fixed script. Nothing from the screen ever becomes part of a script.
fn run_script(script: &'static str, timeout: Duration) -> Option<String> {
    let mut child = Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut out = String::new();
        stdout.read_to_string(&mut out).ok().map(|_| out)
    });
    let deadline = Instant::now() + timeout;
    let succeeded = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    let out = reader.join().ok()??;
    succeeded.then_some(out)
}

type ImageResult = Result<Frame, String>;

/// Captures one window on its own: nothing over it, behind it, or attached to it.
fn request_image(window_id: u32, bounds: Bounds, send: Sender<ImageResult>) {
    let on_content = RcBlock::new(move |content: *mut SCShareableContent, error: *mut NSError| {
        // SAFETY: ScreenCaptureKit passes a valid object or null.
        let Some(content) = (unsafe { content.as_ref() }) else {
            let _ = send.send(Err(describe(error)));
            return;
        };
        // SAFETY: plain property reads and object setup, all on live objects.
        unsafe {
            let Some(window) = content.windows().iter().find(|w| w.windowID() == window_id) else {
                let _ = send.send(Err("The window closed before it could be captured".into()));
                return;
            };
            let filter = SCContentFilter::initWithDesktopIndependentWindow(SCContentFilter::alloc(), &window);
            let config = SCStreamConfiguration::new();
            let (width, height) = output_size(bounds, f64::from(filter.pointPixelScale()));
            config.setWidth(width);
            config.setHeight(height);
            config.setShowsCursor(false);
            config.setIgnoreShadowsSingleWindow(true);
            config.setIncludeChildWindows(false);

            let send = send.clone();
            let on_image = RcBlock::new(move |image: *mut CGImage, error: *mut NSError| {
                let result = match image.as_ref() {
                    Some(image) => to_frame(image),
                    None => Err(describe(error)),
                };
                let _ = send.send(result);
            });
            SCScreenshotManager::captureImageWithFilter_configuration_completionHandler(
                &filter,
                &config,
                Some(&on_image),
            );
        }
    });
    // SAFETY: the block is copied by the framework and matches the documented signature.
    unsafe {
        SCShareableContent::getShareableContentExcludingDesktopWindows_onScreenWindowsOnly_completionHandler(
            true,
            true,
            &on_content,
        )
    };
}

fn output_size(bounds: Bounds, scale: f64) -> (usize, usize) {
    let (width, height) = (bounds.width * scale, bounds.height * scale);
    let shrink = (MAX_SIDE / width.max(height)).min(1.0);
    (
        (width * shrink).round().max(1.0) as usize,
        (height * shrink).round().max(1.0) as usize,
    )
}

fn describe(error: *mut NSError) -> String {
    // SAFETY: null or a valid error for the length of the callback.
    match unsafe { error.as_ref() } {
        Some(error) => error.localizedDescription().to_string(),
        None => "macOS couldn't capture the window".into(),
    }
}

/// Redraws the image into a buffer whose layout we chose, rather than trusting the source's.
fn to_frame(image: &CGImage) -> ImageResult {
    let (width, height) = (CGImage::width(Some(image)), CGImage::height(Some(image)));
    let mut rgba = vec![0u8; width * height * 4];
    let space = CGColorSpace::new_device_rgb();
    // SAFETY: the buffer is width * height * 4 bytes and outlives the context, which is dropped in this block.
    let context = unsafe {
        CGBitmapContextCreate(
            rgba.as_mut_ptr() as *mut c_void,
            width,
            height,
            8,
            width * 4,
            space.as_deref(),
            CGImageAlphaInfo::NoneSkipLast.0,
        )
    };
    let context = context.ok_or("Couldn't read the captured image")?;
    let rect = CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(width as f64, height as f64));
    CGContext::draw_image(Some(&context), rect, Some(image));
    drop(context);
    let rgb = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|[r, g, b, _]| [*r, *g, *b])
        .collect();
    RgbImage::from_raw(width as u32, height as u32, rgb)
        .map(Frame)
        .ok_or("Couldn't read the captured image".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Bounds = Bounds {
        x: 10.0,
        y: 40.0,
        width: 1200.0,
        height: 800.0,
    };

    fn answer(mode: &str, x: u32) -> String {
        format!(
            r#"{{"mode":"{mode}","url":"https://a.com","title":"A","bounds":{{"x":{x},"y":40,"width":1200,"height":800}}}}"#
        )
    }

    #[test]
    fn reads_a_browsers_answer() {
        assert!(!parse_page(&answer("normal", 10), BOUNDS).unwrap().private);
        assert!(parse_page(&answer("incognito", 10), BOUNDS).unwrap().private);
        assert!(parse_page(&answer("something new", 10), BOUNDS).unwrap().private);
    }

    #[test]
    fn rejects_an_answer_about_another_window_or_a_broken_one() {
        assert!(parse_page(&answer("normal", 300), BOUNDS).is_none());
        assert!(parse_page("", BOUNDS).is_none());
        assert!(parse_page(r#"{"mode":null}"#, BOUNDS).is_none());
    }

    #[test]
    fn limits_capture_size() {
        assert_eq!(
            output_size(
                Bounds {
                    width: 3000.0,
                    height: 1500.0,
                    ..BOUNDS
                },
                2.0
            ),
            (1568, 784)
        );
        assert_eq!(
            output_size(
                Bounds {
                    width: 400.0,
                    height: 300.0,
                    ..BOUNDS
                },
                1.0
            ),
            (400, 300)
        );
    }

    #[test]
    fn slow_scripts_are_stopped() {
        let began = Instant::now();
        assert_eq!(run_script("delay(20)", Duration::from_millis(300)), None);
        assert!(began.elapsed() < Duration::from_secs(5));
        assert_eq!(run_script("'ok'", Duration::from_secs(10)).as_deref(), Some("ok\n"));
    }

    /// Reads the real system without capturing or asking for any permission.
    #[test]
    fn describes_the_real_system() {
        let system = System::new();
        println!("web apps: {:?}", system.web_apps);
        println!(
            "can capture: {}, secure input: {}",
            system.can_capture(),
            system.secure_input()
        );
        for app in system.running_apps() {
            println!("running: {} ({}) browser={}", app.name, app.id, app.is_browser);
        }
        println!(
            "front: {:?}",
            system.front_window().map(|w| (w.app_id, w.window_id, w.bounds))
        );
    }

    /// Photographs Backseat's own window and nothing else.
    /// Run with Backseat open: cargo test captures_backseat -- --ignored
    #[test]
    #[ignore = "needs Backseat open and Screen Recording permission"]
    fn captures_backseat_itself() {
        let options = CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements;
        let list = CGWindowListCopyWindowInfo(options, kCGNullWindowID).unwrap();
        // SAFETY: as in `front_window`.
        let list: &NSArray<Info> = unsafe { &*(&*list as *const _ as *const NSArray<Info>) };
        let own = list.iter().find(|info| {
            info.objectForKey(&NSString::from_str("kCGWindowOwnerName"))
                .and_then(|n| n.downcast::<NSString>().ok())
                .is_some_and(|n| n.to_string().eq_ignore_ascii_case("backseat"))
        });
        let window = FrontWindow {
            window_id: number(&own.expect("Backseat isn't open"), "kCGWindowNumber").unwrap() as u32,
            bounds: Bounds {
                width: 340.0,
                height: 560.0,
                ..BOUNDS
            },
            ..Default::default()
        };
        let frame = System::new().capture(&window).unwrap();
        assert!(
            frame.0.pixels().any(|p| p != frame.0.get_pixel(0, 0)),
            "the picture is blank"
        );
        if let Some(path) = std::env::var_os("BACKSEAT_TEST_IMAGE") {
            frame.0.save(path).unwrap();
        }
    }
}
