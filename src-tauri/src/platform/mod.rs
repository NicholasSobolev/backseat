//! Everything that talks to the operating system. A Windows version goes beside `macos`.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(not(target_os = "macos"))]
mod unsupported;
#[cfg(not(target_os = "macos"))]
pub use unsupported::*;

pub struct RunningApp {
    pub id: String,
    pub name: String,
    pub is_browser: bool,
}
