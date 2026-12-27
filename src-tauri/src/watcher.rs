//! Watches the window in front, and is the only code that may take a picture of it.

use crate::frame::{Fingerprint, Frame};
use crate::policy::{self, FrontWindow, Page, Reason};
use serde::Serialize;
use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// At most one capture in this long, whether or not anything changed.
pub const CAPTURE_INTERVAL: Duration = Duration::from_secs(60);

/// What the watcher needs from the operating system.
pub trait Platform: Send + Sync {
    fn front_window(&self) -> Option<FrontWindow>;
    fn secure_input(&self) -> bool;
    /// Only called once the browser itself has passed its checks.
    fn page(&self, window: &FrontWindow) -> Option<Page>;
    fn capture(&self, window: &FrontWindow) -> Result<Frame, String>;
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum Status {
    Idle,
    Paused,
    Watching {
        app: String,
    },
    /// Backseat itself is in front, or nothing is.
    Waiting,
    Blocked {
        app: String,
        reason: Reason,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum Look {
    New {
        app: String,
        image: String,
    },
    Unchanged {
        app: String,
    },
    /// The window changed while the picture was being taken, so it was thrown away.
    Discarded {
        app: String,
    },
    Failed {
        app: String,
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Status(Status),
    Look(Look),
}

struct Session {
    allowed: HashSet<String>,
    paused: bool,
    last_seen: Option<(u32, Fingerprint)>,
}

struct State {
    session: Option<Session>,
    /// Goes up on every start, pause, resume and end, so work begun earlier can be thrown away.
    epoch: u64,
    status: Status,
    /// Kept across sessions, so restarting one can't get around the limit.
    last_capture: Option<Instant>,
}

pub struct Watcher<P> {
    platform: P,
    state: Mutex<State>,
    emit: Box<dyn Fn(Event) + Send + Sync>,
}

impl<P: Platform> Watcher<P> {
    pub fn new(platform: P, emit: impl Fn(Event) + Send + Sync + 'static) -> Self {
        let state = State {
            session: None,
            epoch: 0,
            status: Status::Idle,
            last_capture: None,
        };
        Self {
            platform,
            state: Mutex::new(state),
            emit: Box::new(emit),
        }
    }

    pub fn start(&self, allowed: HashSet<String>) {
        let mut state = self.lock();
        state.epoch += 1;
        state.session = Some(Session {
            allowed,
            paused: false,
            last_seen: None,
        });
        self.set_status(&mut state, Status::Waiting);
    }

    pub fn end(&self) {
        let mut state = self.lock();
        state.epoch += 1;
        state.session = None;
        self.set_status(&mut state, Status::Idle);
    }

    pub fn set_paused(&self, paused: bool) {
        let mut state = self.lock();
        let Some(session) = state.session.as_mut() else { return };
        if session.paused == paused {
            return;
        }
        session.paused = paused;
        state.epoch += 1;
        self.set_status(&mut state, if paused { Status::Paused } else { Status::Waiting });
    }

    pub fn toggle_paused(&self) {
        let paused = self.lock().session.as_ref().map(|s| s.paused);
        if let Some(paused) = paused {
            self.set_paused(!paused);
        }
    }

    pub fn status(&self) -> Status {
        self.lock().status.clone()
    }

    /// One step. `indicator_visible` is whether the person can see that chat is watching.
    pub fn tick(&self, now: Instant, indicator_visible: bool) {
        let (epoch, allowed, due) = {
            let state = self.lock();
            let Some(session) = state.session.as_ref().filter(|s| !s.paused) else {
                return;
            };
            let due = state
                .last_capture
                .is_none_or(|at| now.saturating_duration_since(at) >= CAPTURE_INTERVAL);
            (state.epoch, session.allowed.clone(), due)
        };

        let seen = if indicator_visible {
            self.observe(&allowed)
        } else {
            None
        };
        let Some((window, page, verdict)) = seen else {
            self.update(epoch, |watcher, state| watcher.set_status(state, Status::Waiting));
            return;
        };
        let app = window.app_name.clone();

        let status = match verdict {
            Ok(()) => Status::Watching { app: app.clone() },
            Err(reason) => Status::Blocked {
                app: app.clone(),
                reason,
            },
        };
        let may_capture = verdict.is_ok() && due;
        let current = self.update(epoch, |watcher, state| {
            watcher.set_status(state, status);
            if may_capture {
                state.last_capture = Some(now);
            }
        });
        if !current || !may_capture {
            return;
        }

        let frame = self.platform.capture(&window);
        // A tab or window can change mid-capture, so the picture only counts if
        // what's in front is still the same thing and still allowed.
        let unchanged = self.observe(&allowed).is_some_and(|(after, after_page, verdict)| {
            verdict.is_ok() && after.window_id == window.window_id && after_page.map(|p| p.url) == page.map(|p| p.url)
        });

        self.update(epoch, |watcher, state| {
            let Some(session) = state.session.as_mut() else { return };
            let look = match frame {
                _ if !unchanged => Look::Discarded { app },
                Err(message) => Look::Failed { app, message },
                Ok(frame) => {
                    let fingerprint = frame.fingerprint();
                    let is_new = session
                        .last_seen
                        .as_ref()
                        .is_none_or(|(id, last)| *id != window.window_id || fingerprint.differs_from(last));
                    if !is_new {
                        Look::Unchanged { app }
                    } else {
                        match frame.to_jpeg_data_url() {
                            Ok(image) => {
                                session.last_seen = Some((window.window_id, fingerprint));
                                Look::New { app, image }
                            }
                            Err(error) => Look::Failed {
                                app,
                                message: error.to_string(),
                            },
                        }
                    }
                }
            };
            (watcher.emit)(Event::Look(look));
        });
    }

    fn observe(&self, allowed: &HashSet<String>) -> Option<(FrontWindow, Option<Page>, Result<(), Reason>)> {
        let window = self.platform.front_window()?;
        if let Err(reason) = policy::check_window(&window, allowed, self.platform.secure_input()) {
            return Some((window, None, Err(reason)));
        }
        if !policy::is_supported_browser(&window.app_id) {
            return Some((window, None, Ok(())));
        }
        let page = self.platform.page(&window);
        let verdict = policy::check_page(page.as_ref());
        Some((window, page, verdict))
    }

    /// Apply a change unless the session was paused, ended or restarted since `epoch`.
    fn update(&self, epoch: u64, change: impl FnOnce(&Self, &mut State)) -> bool {
        let mut state = self.lock();
        if state.epoch != epoch {
            return false;
        }
        change(self, &mut state);
        true
    }

    fn set_status(&self, state: &mut State, status: Status) {
        if state.status != status {
            state.status = status.clone();
            (self.emit)(Event::Status(status));
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests;
