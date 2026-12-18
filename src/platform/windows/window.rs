// SPDX-License-Identifier: Apache-2.0
//! Win32 top-level window and blocking native message pump.

use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use crate::error::{Error, Result};
use crate::gfx::framebuffer::Framebuffer;
use crate::gfx::geometry::Rect;
use crate::platform::event::PlatformEvent;
use crate::platform::{Window, WindowConfig};

use super::ffi;

const CLASS_NAME: &[u16] = &[
    b'l' as u16,
    b'o' as u16,
    b'c' as u16,
    b'a' as u16,
    b'l' as u16,
    b'c' as u16,
    b'o' as u16,
    b'd' as u16,
    b'e' as u16,
    0,
];
const WS_OVERLAPPEDWINDOW: u32 = 0x00cf_0000;
const CW_USEDEFAULT: i32 = i32::MIN;
const SW_SHOW: i32 = 5;
const WM_CLOSE: u32 = 0x0010;
const WM_DESTROY: u32 = 0x0002;
const PM_REMOVE: u32 = 1;
const QS_ALLINPUT: u32 = 0x04ff;
const MWMO_INPUTAVAILABLE: u32 = 0x0004;
const WAIT_FAILED: u32 = u32::MAX;
const MAX_QUEUED_EVENTS: usize = 4096;
const MAX_TITLE_BYTES: usize = 4096;

static EVENTS: OnceLock<Mutex<VecDeque<PlatformEvent>>> = OnceLock::new();
static EVENT_OVERFLOW: AtomicBool = AtomicBool::new(false);

/// A native Win32 window.
pub struct WindowsWindow {
    hwnd: ffi::Hwnd,
    width: u32,
    height: u32,
    closed: bool,
}

impl WindowsWindow {
    /// Registers the application class and creates a visible top-level window.
    pub fn open(config: WindowConfig) -> Result<Self> {
        if config.width == 0 || config.height == 0 {
            return Err(Error::new("the requested window size must be non-zero"));
        }
        validate_title(&config.title)?;
        set_process_dpi_aware()?;
        EVENTS.get_or_init(|| Mutex::new(VecDeque::new()));
        let title: Vec<u16> = config.title.encode_utf16().chain(Some(0)).collect();
        let instance = {
            // SAFETY: A null module name requests the current process module; no pointer is retained.
            unsafe { ffi::GetModuleHandleW(ptr::null()) }
        };
        if instance.is_null() {
            return Err(last_error("could not locate the application module"));
        }
        let class = ffi::WindowClassW {
            style: 3,
            window_proc: Some(window_proc),
            class_extra: 0,
            window_extra: 0,
            instance,
            icon: ptr::null_mut(),
            cursor: ptr::null_mut(),
            background: ptr::null_mut(),
            menu_name: ptr::null(),
            class_name: CLASS_NAME.as_ptr(),
        };
        let registered = {
            // SAFETY: `class` and its UTF-16 names remain valid for the duration of this call.
            unsafe { ffi::RegisterClassW(&class) }
        };
        if registered == 0 {
            let error_code = unsafe {
                // SAFETY: GetLastError has no preconditions and reads this thread's Win32 error.
                ffi::GetLastError()
            };
            if error_code != 1410 {
                return Err(last_error(
                    "could not register the application window class",
                ));
            }
        }
        let hwnd = {
            // SAFETY: The class name and title are NUL-terminated UTF-16; null optional handles
            // request a top-level window, and the OS owns the returned HWND.
            unsafe {
                ffi::CreateWindowExW(
                    0,
                    CLASS_NAME.as_ptr(),
                    title.as_ptr(),
                    WS_OVERLAPPEDWINDOW,
                    CW_USEDEFAULT,
                    CW_USEDEFAULT,
                    config.width.min(i32::MAX as u32) as i32,
                    config.height.min(i32::MAX as u32) as i32,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    instance,
                    ptr::null_mut::<c_void>(),
                )
            }
        };
        if hwnd.is_null() {
            return Err(last_error("could not create the application window"));
        }
        {
            // SAFETY: `hwnd` is a live window returned by CreateWindowExW.
            unsafe {
                ffi::ShowWindow(hwnd, SW_SHOW);
                ffi::UpdateWindow(hwnd);
            }
        }
        let mut client = ffi::Rect::default();
        let measured = unsafe {
            // SAFETY: `hwnd` is live and `client` is writable storage for the returned rectangle.
            ffi::GetClientRect(hwnd, &mut client)
        };
        if measured == 0 {
            let error = last_error("could not measure the initial window size");
            unsafe {
                // SAFETY: This constructor created the HWND and no Window owner was returned.
                ffi::DestroyWindow(hwnd);
            }
            return Err(error);
        }
        Ok(Self {
            hwnd,
            width: client.right.saturating_sub(client.left).max(0) as u32,
            height: client.bottom.saturating_sub(client.top).max(0) as u32,
            closed: false,
        })
    }

    fn pump_messages(&mut self, timeout: Duration) -> Result<()> {
        let timeout_ms = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX);
        let result = {
            // SAFETY: No handles are supplied; the call waits only for this thread's input queue.
            unsafe {
                ffi::MsgWaitForMultipleObjectsEx(
                    0,
                    ptr::null(),
                    timeout_ms,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                )
            }
        };
        if result == WAIT_FAILED {
            return Err(last_error("could not wait for window input"));
        }
        let mut message = ffi::Message::default();
        loop {
            let has_message = {
                // SAFETY: `message` points to writable storage of the documented MSG-compatible
                // layout for the duration of the call.
                unsafe { ffi::PeekMessageW(&mut message, ptr::null_mut(), 0, 0, PM_REMOVE) }
            };
            if has_message == 0 {
                break;
            }
            if message.message == 0x0012 {
                self.closed = true;
                push_event(PlatformEvent::CloseRequested);
                continue;
            }
            {
                // SAFETY: The message was initialized by PeekMessageW and is passed immediately
                // to the corresponding Win32 dispatch functions.
                unsafe {
                    ffi::TranslateMessage(&message);
                    ffi::DispatchMessageW(&message);
                }
            }
        }
        Ok(())
    }
}

impl Window for WindowsWindow {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn set_title(&mut self, title: &str) -> Result<()> {
        validate_title(title)?;
        let wide: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
        let changed = {
            // SAFETY: `wide` is NUL-terminated and remains alive for the duration of the call.
            unsafe { ffi::SetWindowTextW(self.hwnd, wide.as_ptr()) }
        };
        if changed == 0 {
            return Err(last_error("could not update the window title"));
        }
        Ok(())
    }

    fn poll_event(&mut self, timeout: Duration) -> Result<Option<PlatformEvent>> {
        if EVENT_OVERFLOW.swap(false, Ordering::Relaxed) {
            return Err(Error::new(
                "too much window input arrived at once; some events could not be queued",
            ));
        }
        if let Some(event) = pop_event() {
            return Ok(Some(self.update_event(event)));
        }
        if self.closed {
            return Ok(Some(PlatformEvent::CloseRequested));
        }
        self.pump_messages(timeout)?;
        if EVENT_OVERFLOW.swap(false, Ordering::Relaxed) {
            return Err(Error::new(
                "too much window input arrived at once; some events could not be queued",
            ));
        }
        Ok(pop_event().map(|event| self.update_event(event)))
    }

    fn scale_factor(&self) -> f32 {
        super::dpi::scale(self.hwnd).factor()
    }

    fn present(&mut self, framebuffer: &Framebuffer, damage: &[Rect]) -> Result<()> {
        super::present::present(self.hwnd, framebuffer, damage)
    }

    fn set_clipboard_text(&mut self, text: &str) -> Result<()> {
        super::clipboard::set_text(self.hwnd, text)
    }

    fn clipboard_text(&mut self) -> Result<Option<String>> {
        super::clipboard::get_text(self.hwnd)
    }
}

impl WindowsWindow {
    fn update_event(&mut self, event: PlatformEvent) -> PlatformEvent {
        if let PlatformEvent::Resized { width, height } = event {
            self.width = width;
            self.height = height;
        }
        if event == PlatformEvent::CloseRequested {
            self.closed = true;
        }
        event
    }
}

impl Drop for WindowsWindow {
    fn drop(&mut self) {
        if !self.hwnd.is_null() && !self.closed {
            // SAFETY: This object uniquely owns the HWND and calls DestroyWindow at most once.
            unsafe {
                ffi::DestroyWindow(self.hwnd);
            }
            self.hwnd = ptr::null_mut();
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: ffi::Hwnd,
    message: u32,
    wparam: ffi::Wparam,
    lparam: ffi::Lparam,
) -> ffi::Lresult {
    match message {
        WM_CLOSE => {
            push_event(PlatformEvent::CloseRequested);
            // SAFETY: The callback is executing on the window's owning thread and `hwnd` is the
            // valid handle provided by Windows for this message.
            unsafe {
                ffi::DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            // SAFETY: Posting quit is valid from the thread that owns this window.
            unsafe {
                ffi::PostQuitMessage(0);
            }
            0
        }
        _ => {
            if let Some(event) = super::input::decode_message(message, wparam, lparam) {
                push_event(event);
                if message != 0x000f {
                    return 0;
                }
            }
            // SAFETY: For unhandled messages, Windows requires forwarding the original arguments
            // to DefWindowProcW while the callback's HWND is valid.
            unsafe { ffi::DefWindowProcW(hwnd, message, wparam, lparam) }
        }
    }
}

fn push_event(event: PlatformEvent) {
    if let Some(events) = EVENTS.get() {
        let mut events = events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if events.len() >= MAX_QUEUED_EVENTS {
            if event == PlatformEvent::CloseRequested {
                events.clear();
            } else {
                EVENT_OVERFLOW.store(true, Ordering::Relaxed);
                return;
            }
        }
        events.push_back(event);
    }
}

fn pop_event() -> Option<PlatformEvent> {
    EVENTS.get().and_then(|events| {
        events
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .pop_front()
    })
}

fn last_error(context: &str) -> Error {
    let code = unsafe {
        // SAFETY: GetLastError has no preconditions and reads this thread's Win32 error code.
        ffi::GetLastError()
    };
    Error::new(format!("{context} (Windows error {code})"))
}

fn set_process_dpi_aware() -> Result<()> {
    let enabled = {
        // SAFETY: The call changes only the current process DPI virtualization setting.
        unsafe { ffi::SetProcessDPIAware() }
    };
    if enabled != 0 {
        return Ok(());
    }
    let code = unsafe {
        // SAFETY: GetLastError has no preconditions and reads this thread's Win32 error code.
        ffi::GetLastError()
    };
    if code == 5 {
        return Ok(());
    }
    Err(Error::new(format!(
        "could not enable Windows DPI awareness (Windows error {code})"
    )))
}

fn validate_title(title: &str) -> Result<()> {
    if title.len() > MAX_TITLE_BYTES || title.contains('\0') {
        return Err(Error::new("the window title is invalid or too long"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_title;

    #[test]
    fn title_validation_rejects_embedded_nuls_and_oversized_input() {
        assert!(validate_title("localcode").is_ok());
        assert!(validate_title("bad\0title").is_err());
        assert!(validate_title(&"x".repeat(4097)).is_err());
    }
}
