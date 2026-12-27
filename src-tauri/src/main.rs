#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod frame;
mod platform;
mod policy;
mod settings;
mod watcher;

use platform::System;
use serde::Serialize;
use settings::{AllowedApp, Settings};
use std::{
    collections::HashSet,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use watcher::{Event, Status, Watcher};

/// How often to check what's in front. This reads names only; capturing has its own, slower limit.
const CHECK_INTERVAL: Duration = Duration::from_secs(1);
const PAUSE_HOTKEY: &str = "Ctrl+Alt+P";

type AppWatcher = Watcher<System>;

struct Shared {
    settings_path: PathBuf,
    hotkey_works: bool,
}

#[derive(Serialize)]
struct AppChoice {
    id: String,
    name: String,
    allowed: bool,
    /// Set when this app can never be allowed.
    blocked: Option<policy::Reason>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Setup {
    apps: Vec<AppChoice>,
    can_capture: bool,
    hotkey_works: bool,
}

#[tauri::command(async)]
fn setup(shared: State<Shared>) -> Setup {
    let system = System::new();
    let saved = settings::load(&shared.settings_path).allowed;
    let mut apps: Vec<AppChoice> = system
        .running_apps()
        .into_iter()
        .map(|app| {
            let blocked = policy::never_allowed(&app.id, app.is_browser);
            AppChoice {
                allowed: blocked.is_none() && saved.iter().any(|s| s.id == app.id),
                blocked,
                id: app.id,
                name: app.name,
            }
        })
        .collect();
    for app in saved {
        if !apps.iter().any(|a| a.id == app.id) && policy::never_allowed(&app.id, false).is_none() {
            apps.push(AppChoice {
                id: app.id,
                name: app.name,
                allowed: true,
                blocked: None,
            });
        }
    }
    apps.sort_by_key(|app| (app.blocked.is_some(), app.name.to_lowercase()));
    apps.dedup_by(|a, b| a.id == b.id);
    Setup {
        apps,
        can_capture: system.can_capture(),
        hotkey_works: shared.hotkey_works,
    }
}

#[tauri::command(async)]
fn request_capture_permission() {
    System::new().request_capture();
}

#[tauri::command]
fn relaunch(app: AppHandle) {
    app.restart();
}

#[tauri::command(async)]
fn start_session(allowed: Vec<AllowedApp>, shared: State<Shared>, watcher: State<AppWatcher>) -> Result<(), String> {
    let ids: HashSet<String> = allowed.iter().map(|app| app.id.clone()).collect();
    settings::save(&shared.settings_path, &Settings { allowed })
        .map_err(|e| format!("Couldn't save your app choices: {e}"))?;
    watcher.start(ids);
    Ok(())
}

#[tauri::command(async)]
fn set_paused(paused: bool, watcher: State<AppWatcher>) {
    watcher.set_paused(paused);
}

#[tauri::command(async)]
fn end_session(watcher: State<AppWatcher>) {
    watcher.end();
}

#[tauri::command(async)]
fn status(watcher: State<AppWatcher>) -> Status {
    watcher.status()
}

/// Capture only counts as visible to the person while this window is on screen.
fn indicator_visible(app: &AppHandle) -> bool {
    app.get_webview_window("main")
        .is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(true))
}

fn main() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _, event| {
                    if event.state() == ShortcutState::Pressed {
                        let app = app.clone();
                        thread::spawn(move || {
                            app.state::<AppWatcher>().toggle_paused();
                            // The demo pauses itself; it has nothing to do with capture.
                            let _ = app.emit("pause-hotkey", ());
                        });
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            setup,
            request_capture_permission,
            relaunch,
            start_session,
            set_paused,
            end_session,
            status
        ])
        .setup(|app| {
            // An accessory app has no Dock icon, and macOS lets its window
            // float above other apps' full-screen spaces.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let hotkey = app.global_shortcut().register(PAUSE_HOTKEY);
            if let Err(error) = &hotkey {
                eprintln!("Couldn't register {PAUSE_HOTKEY}: {error}");
            }
            app.manage(Shared {
                settings_path: app.path().app_config_dir()?.join("settings.json"),
                hotkey_works: hotkey.is_ok(),
            });

            let handle = app.handle().clone();
            app.manage(Watcher::new(System::new(), move |event| {
                let sent = match event {
                    Event::Status(status) => handle.emit("status", status),
                    Event::Look(look) => handle.emit("look", look),
                };
                if let Err(error) = sent {
                    eprintln!("Couldn't update the window: {error}");
                }
            }));

            let handle = app.handle().clone();
            thread::spawn(move || loop {
                let visible = indicator_visible(&handle);
                handle.state::<AppWatcher>().tick(Instant::now(), visible);
                thread::sleep(CHECK_INTERVAL);
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start Backseat");
}
