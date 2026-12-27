//! Sees nothing, so Backseat can run but never capture.

use super::RunningApp;
use crate::frame::Frame;
use crate::policy::{FrontWindow, Page};
use crate::watcher::Platform;

pub struct System;

impl System {
    pub fn new() -> Self {
        Self
    }
    pub fn running_apps(&self) -> Vec<RunningApp> {
        Vec::new()
    }
    pub fn can_capture(&self) -> bool {
        false
    }
    pub fn request_capture(&self) {}
}

impl Platform for System {
    fn front_window(&self) -> Option<FrontWindow> {
        None
    }
    fn secure_input(&self) -> bool {
        true
    }
    fn page(&self, _: &FrontWindow) -> Option<Page> {
        None
    }
    fn capture(&self, _: &FrontWindow) -> Result<Frame, String> {
        Err("Capture isn't supported on this system yet".into())
    }
}
