// SPDX-License-Identifier: Apache-2.0
//! Native window abstraction and platform event types.

pub mod clipboard;
pub mod cursor_icon;
pub mod dpi;
pub mod event;
pub mod fsync;
#[cfg(target_os = "linux")]
pub mod linux;
pub mod process;
#[cfg(target_os = "windows")]
pub mod windows;

use std::time::Duration;

use crate::error::{Error, Result};
use crate::gfx::framebuffer::Framebuffer;
use crate::gfx::geometry::Rect;

pub use event::PlatformEvent;

/// Initial dimensions and title for a native top-level window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowConfig {
    /// User-visible title.
    pub title: String,
    /// Requested window width in native pixels.
    pub width: u32,
    /// Requested window height in native pixels.
    pub height: u32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "localcode".to_owned(),
            width: 1000,
            height: 700,
        }
    }
}

/// A native window that returns platform-neutral input and lifecycle events.
pub trait Window {
    /// Returns the current drawable client-area size in physical pixels.
    fn size(&self) -> (u32, u32);

    /// Changes the user-visible window title.
    fn set_title(&mut self, title: &str) -> Result<()>;

    /// Waits for the next event up to `timeout`; `None` means the interval elapsed.
    fn poll_event(&mut self, timeout: Duration) -> Result<Option<PlatformEvent>>;

    /// Returns the display scale associated with this window.
    fn scale_factor(&self) -> f32;

    /// Presents changed framebuffer regions to the native window.
    fn present(&mut self, framebuffer: &Framebuffer, damage: &[Rect]) -> Result<()>;

    /// Copies plain text to the system clipboard.
    fn set_clipboard_text(&mut self, text: &str) -> Result<()>;

    /// Reads plain text from the system clipboard, if available.
    fn clipboard_text(&mut self) -> Result<Option<String>>;
}

/// Creates the native window for the current supported platform.
pub fn open_window(config: WindowConfig) -> Result<Box<dyn Window>> {
    #[cfg(target_os = "linux")]
    {
        return Ok(Box::new(linux::x11_window::X11Window::open(config)?));
    }
    #[cfg(target_os = "windows")]
    {
        return Ok(Box::new(windows::window::WindowsWindow::open(config)?));
    }
    #[allow(unreachable_code)]
    Err(Error::new(
        "native windows are not supported on this platform",
    ))
}

#[cfg(test)]
mod tests {
    use super::WindowConfig;

    #[test]
    fn default_window_size_is_usable() {
        let config = WindowConfig::default();
        assert_eq!((config.width, config.height), (1000, 700));
    }
}
