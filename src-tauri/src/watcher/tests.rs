use super::*;
use image::{Rgb, RgbImage};
use std::sync::{Arc, OnceLock, Weak};

const FL: &str = "com.image-line.flstudio";

/// A pretend screen that counts how often it is photographed.
struct Screen {
    window: Option<FrontWindow>,
    page: Option<Page>,
    secure_input: bool,
    shade: u8,
    captures: usize,
    page_reads: usize,
}

type MidCapture = Box<dyn Fn(&mut Screen) + Send + Sync>;

struct Fake {
    screen: Arc<Mutex<Screen>>,
    mid_capture: Arc<OnceLock<MidCapture>>,
}

impl Platform for Fake {
    fn front_window(&self) -> Option<FrontWindow> {
        self.screen.lock().unwrap().window.clone()
    }
    fn secure_input(&self) -> bool {
        self.screen.lock().unwrap().secure_input
    }
    fn page(&self, _: &FrontWindow) -> Option<Page> {
        let mut screen = self.screen.lock().unwrap();
        screen.page_reads += 1;
        screen.page.clone()
    }
    fn capture(&self, _: &FrontWindow) -> Result<Frame, String> {
        let mut screen = self.screen.lock().unwrap();
        screen.captures += 1;
        let frame = Frame(RgbImage::from_pixel(64, 64, Rgb([screen.shade; 3])));
        if let Some(act) = self.mid_capture.get() {
            act(&mut screen);
        }
        Ok(frame)
    }
}

struct Rig {
    watcher: Arc<Watcher<Fake>>,
    screen: Arc<Mutex<Screen>>,
    mid_capture: Arc<OnceLock<MidCapture>>,
    events: Arc<Mutex<Vec<Event>>>,
    began: Instant,
}

fn window(app_id: &str, window_id: u32) -> FrontWindow {
    FrontWindow {
        app_id: app_id.into(),
        app_name: "App".into(),
        window_id,
        ..Default::default()
    }
}

fn rig(front: &str) -> Rig {
    let screen = Screen {
        window: Some(window(front, 1)),
        page: None,
        secure_input: false,
        shade: 0,
        captures: 0,
        page_reads: 0,
    };
    let screen = Arc::new(Mutex::new(screen));
    let mid_capture = Arc::new(OnceLock::new());
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let fake = Fake {
        screen: screen.clone(),
        mid_capture: mid_capture.clone(),
    };
    let watcher = Arc::new(Watcher::new(fake, move |e| sink.lock().unwrap().push(e)));
    watcher.start([FL.to_string(), policy::CHROME.to_string()].into());
    Rig {
        watcher,
        screen,
        mid_capture,
        events,
        began: Instant::now(),
    }
}

impl Rig {
    fn tick_at(&self, seconds: u64) {
        self.watcher.tick(self.began + Duration::from_secs(seconds), true);
    }
    fn captures(&self) -> usize {
        self.screen.lock().unwrap().captures
    }
    fn looks(&self) -> Vec<Look> {
        let events = self.events.lock().unwrap();
        events
            .iter()
            .filter_map(|e| if let Event::Look(l) = e { Some(l.clone()) } else { None })
            .collect()
    }
    fn show_page(&self, url: &str, private: bool) {
        self.screen.lock().unwrap().page = Some(Page {
            url: url.into(),
            title: String::new(),
            private,
        });
    }
}

#[test]
fn never_captures_an_app_that_was_not_allowed() {
    let rig = rig("com.tinyspeck.slackmacgap");
    (0..600).step_by(2).for_each(|s| rig.tick_at(s));
    assert_eq!(rig.captures(), 0);
    assert_eq!(
        rig.watcher.status(),
        Status::Blocked {
            app: "App".into(),
            reason: policy::NOT_ALLOWED
        }
    );
}

#[test]
fn never_captures_or_questions_a_browser_that_was_not_allowed() {
    let rig = rig(policy::CHROME);
    rig.watcher.start([FL.to_string()].into());
    rig.show_page("https://example.com", false);
    rig.tick_at(0);
    let screen = rig.screen.lock().unwrap();
    assert_eq!((screen.captures, screen.page_reads), (0, 0));
}

#[test]
fn never_captures_blocked_pages() {
    let rig = rig(policy::CHROME);
    rig.tick_at(0); // page can't be read
    for (i, (url, private)) in [
        ("https://mail.google.com", false),
        ("https://chase.com", false),
        ("https://a.com/login", false),
        ("https://a.com", true),
    ]
    .into_iter()
    .enumerate()
    {
        rig.show_page(url, private);
        rig.tick_at(100 * (i as u64 + 1));
    }
    assert_eq!(rig.captures(), 0);
    rig.show_page("https://docs.google.com/document/d/1", false);
    rig.tick_at(900);
    assert_eq!(rig.captures(), 1);
}

#[test]
fn never_captures_while_a_password_is_typed() {
    let rig = rig(FL);
    rig.screen.lock().unwrap().secure_input = true;
    rig.tick_at(0);
    assert_eq!(rig.captures(), 0);
}

#[test]
fn never_captures_without_a_visible_indicator_or_a_session() {
    let rig = rig(FL);
    rig.watcher.tick(rig.began, false);
    assert_eq!(rig.captures(), 0);
    rig.watcher.end();
    rig.tick_at(10);
    assert_eq!(rig.captures(), 0);
}

#[test]
fn captures_at_most_once_a_minute_even_when_everything_changes() {
    let rig = rig(FL);
    for second in 0..=600 {
        {
            let mut screen = rig.screen.lock().unwrap();
            screen.shade = if second % 2 == 0 { 0 } else { 255 };
            screen.window = Some(window(FL, second as u32));
        }
        rig.tick_at(second);
    }
    assert_eq!(rig.captures(), 11); // at 0, 60, ... 600
}

#[test]
fn pausing_or_restarting_does_not_reset_the_limit() {
    let rig = rig(FL);
    rig.tick_at(0);
    for second in 1..60 {
        rig.watcher.set_paused(true);
        rig.watcher.set_paused(false);
        rig.tick_at(second);
    }
    rig.watcher.end();
    rig.watcher.start([FL.to_string()].into());
    rig.tick_at(59);
    assert_eq!(rig.captures(), 1);
}

#[test]
fn keeps_only_pictures_that_changed() {
    let rig = rig(FL);
    rig.tick_at(0);
    rig.tick_at(60);
    rig.screen.lock().unwrap().shade = 200;
    rig.tick_at(120);
    let looks = rig.looks();
    assert!(matches!(looks[0], Look::New { .. }));
    assert_eq!(looks[1], Look::Unchanged { app: "App".into() });
    assert!(matches!(looks[2], Look::New { .. }));
}

#[test]
fn stops_while_paused() {
    let rig = rig(FL);
    rig.watcher.toggle_paused();
    (0..600).for_each(|s| rig.tick_at(s));
    assert_eq!(rig.captures(), 0);
    assert_eq!(rig.watcher.status(), Status::Paused);
    rig.watcher.toggle_paused();
    rig.tick_at(601);
    assert_eq!(rig.captures(), 1);
}

#[test]
fn throws_away_a_picture_if_the_tab_changed_during_capture() {
    let rig = rig(policy::CHROME);
    rig.show_page("https://docs.google.com/document/d/1", false);
    let _ = rig.mid_capture.set(Box::new(|screen| {
        screen.page = Some(Page {
            url: "https://mail.google.com".into(),
            title: String::new(),
            private: false,
        });
    }));
    rig.tick_at(0);
    assert_eq!(rig.captures(), 1);
    assert_eq!(rig.looks(), [Look::Discarded { app: "App".into() }]);
}

#[test]
fn throws_away_a_picture_if_paused_during_capture() {
    let rig = rig(FL);
    let watcher: Weak<Watcher<Fake>> = Arc::downgrade(&rig.watcher);
    let _ = rig
        .mid_capture
        .set(Box::new(move |_| watcher.upgrade().unwrap().set_paused(true)));
    rig.tick_at(0);
    assert_eq!(rig.captures(), 1);
    assert!(rig.looks().is_empty());
}
