// SPDX-License-Identifier: Apache-2.0
//! X11 window creation, event polling, and title management.

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::error::{Error, Result};
use crate::platform::dpi::DpiScale;
use crate::platform::event::PlatformEvent;
use crate::platform::{Window, WindowConfig};

use super::x11_atoms;
use super::x11_auth;
use super::x11_clipboard::X11Clipboard;
use super::x11_input;
use super::x11_wire::{self, SetupInfo};

const WM_NAME: u32 = 39;
const STRING: u32 = 31;
const EVENT_MASK: u32 =
    (1 << 0) | (1 << 1) | (1 << 2) | (1 << 3) | (1 << 6) | (1 << 15) | (1 << 17);
const MAX_TITLE_BYTES: usize = 4096;
const MAX_PENDING_EVENTS: usize = 1024;
const CLIPBOARD_TIMEOUT: Duration = Duration::from_secs(2);

/// A native X11 top-level window connected over the local Unix socket.
pub struct X11Window {
    stream: UnixStream,
    window_id: u32,
    wm_protocols_atom: u32,
    wm_delete_atom: u32,
    clipboard: X11Clipboard,
    width: u32,
    height: u32,
    dpi: DpiScale,
    event_bytes: [u8; 32],
    event_bytes_read: usize,
    pending_events: VecDeque<PlatformEvent>,
    closed: bool,
}

impl X11Window {
    /// Connects to the local X server, creates a window, and maps it.
    pub fn open(config: WindowConfig) -> Result<Self> {
        if config.width == 0
            || config.height == 0
            || config.width > u32::from(u16::MAX)
            || config.height > u32::from(u16::MAX)
        {
            return Err(Error::new(
                "the requested window size is outside supported limits",
            ));
        }
        let display = std::env::var("DISPLAY").map_err(|_| {
            Error::new("No X11 display is available. Start a desktop session and try again.")
        })?;
        if display.len() > 256 {
            return Err(Error::new("the X11 display name is too long"));
        }
        let display_number = display_socket_number(&display)?;
        let socket = PathBuf::from(format!("/tmp/.X11-unix/X{display_number}"));
        let mut stream = UnixStream::connect(socket).map_err(|error| {
            Error::from(error).context("could not connect to the local X11 display")
        })?;
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .map_err(|error| {
                Error::from(error).context("could not configure the X11 connection")
            })?;

        let authorization = x11_auth::authorization(&display)?;
        let setup = x11_wire::setup(
            &mut stream,
            authorization
                .as_ref()
                .map(|(name, data)| (name.as_slice(), data.as_slice())),
        )?;
        let resource_id = allocate_resource_id(setup)?;
        let wm_protocols_atom = x11_wire::intern_atom(&mut stream, "WM_PROTOCOLS")?;
        let wm_delete_atom = x11_wire::intern_atom(&mut stream, "WM_DELETE_WINDOW")?;
        let clipboard = X11Clipboard::new(&mut stream)?;

        let mut window = Self {
            stream,
            window_id: resource_id,
            wm_protocols_atom,
            wm_delete_atom,
            clipboard,
            width: config.width,
            height: config.height,
            dpi: estimate_dpi(setup),
            event_bytes: [0; 32],
            event_bytes_read: 0,
            pending_events: VecDeque::new(),
            closed: false,
        };
        window.create_window(setup.root_window, config.width, config.height)?;
        window.set_title(&config.title)?;
        window.set_window_protocol()?;
        window.map()?;
        window.stream.set_read_timeout(None).map_err(|error| {
            Error::from(error).context("could not configure the X11 connection")
        })?;
        Ok(window)
    }

    fn create_window(&mut self, root: u32, width: u32, height: u32) -> Result<()> {
        let mut request = Vec::with_capacity(40);
        request.extend_from_slice(&[1, 0]);
        request.extend_from_slice(&10_u16.to_le_bytes());
        x11_atoms::put_u32(&mut request, self.window_id);
        x11_atoms::put_u32(&mut request, root);
        request.extend_from_slice(&[0; 4]);
        x11_atoms::put_u16(&mut request, width as u16);
        x11_atoms::put_u16(&mut request, height as u16);
        x11_atoms::put_u16(&mut request, 0);
        x11_atoms::put_u16(&mut request, 1);
        x11_atoms::put_u32(&mut request, 0);
        x11_atoms::put_u32(&mut request, (1 << 1) | (1 << 11));
        x11_atoms::put_u32(&mut request, 0x0020_2020);
        x11_atoms::put_u32(&mut request, EVENT_MASK);
        x11_wire::send_request(&mut self.stream, &request)
    }

    fn set_window_protocol(&mut self) -> Result<()> {
        x11_atoms::change_property(
            &mut self.stream,
            self.window_id,
            self.wm_protocols_atom,
            4,
            32,
            &self.wm_delete_atom.to_le_bytes(),
        )
    }

    fn map(&mut self) -> Result<()> {
        x11_wire::send_request(
            &mut self.stream,
            &[
                8,
                0,
                2,
                0,
                self.window_id as u8,
                (self.window_id >> 8) as u8,
                (self.window_id >> 16) as u8,
                (self.window_id >> 24) as u8,
            ],
        )?;
        self.stream
            .flush()
            .map_err(|error| Error::from(error).context("could not show the X11 window"))
    }

    fn read_event(&mut self, timeout: Duration) -> Result<Option<[u8; 32]>> {
        if timeout.is_zero() {
            return Ok(None);
        }
        let deadline = Instant::now() + timeout;
        while self.event_bytes_read < self.event_bytes.len() {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(None);
            }
            self.stream
                .set_read_timeout(Some(remaining))
                .map_err(|error| Error::from(error).context("could not wait for X11 input"))?;
            match self
                .stream
                .read(&mut self.event_bytes[self.event_bytes_read..])
            {
                Ok(0) => {
                    self.closed = true;
                    return Ok(Some([0; 32]));
                }
                Ok(bytes_read) => self.event_bytes_read += bytes_read,
                Err(error)
                    if error.kind() == std::io::ErrorKind::TimedOut
                        || error.kind() == std::io::ErrorKind::WouldBlock =>
                {
                    return Ok(None)
                }
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(Error::from(error).context("could not read an X11 event")),
            }
        }
        let event = self.event_bytes;
        self.event_bytes_read = 0;
        Ok(Some(event))
    }

    fn handle_event(&mut self, event: [u8; 32]) -> Result<Option<PlatformEvent>> {
        if self.clipboard.serve_request(&mut self.stream, &event)? {
            self.stream.flush().map_err(|error| {
                Error::from(error).context("could not serve X11 clipboard text")
            })?;
            return Ok(None);
        }
        let decoded = x11_input::decode_event(&event, self.wm_protocols_atom, self.wm_delete_atom);
        if let Some((width, height)) = decoded.size {
            self.width = width;
            self.height = height;
        }
        self.closed |= decoded.closed;
        Ok(decoded.event)
    }

    fn queue_pending(&mut self, event: PlatformEvent) -> Result<()> {
        if self.pending_events.len() >= MAX_PENDING_EVENTS {
            return Err(Error::new(
                "too many native events arrived during clipboard access",
            ));
        }
        self.pending_events.push_back(event);
        Ok(())
    }
}

impl Window for X11Window {
    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn set_title(&mut self, title: &str) -> Result<()> {
        if title.len() > MAX_TITLE_BYTES || title.contains('\0') {
            return Err(Error::new("the window title exceeds the size limit"));
        }
        x11_atoms::change_property(
            &mut self.stream,
            self.window_id,
            WM_NAME,
            STRING,
            8,
            title.as_bytes(),
        )?;
        self.stream
            .flush()
            .map_err(|error| Error::from(error).context("could not update the X11 window title"))
    }

    fn poll_event(&mut self, timeout: Duration) -> Result<Option<PlatformEvent>> {
        if let Some(event) = self.pending_events.pop_front() {
            return Ok(Some(event));
        }
        if self.closed {
            return Ok(Some(PlatformEvent::CloseRequested));
        }
        let timeout = timeout.min(Duration::from_secs(86_400));
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Ok(None);
            }
            if let Some(event) = self.read_event(remaining)? {
                if self.closed {
                    return Ok(Some(PlatformEvent::CloseRequested));
                }
                if let Some(decoded) = self.handle_event(event)? {
                    return Ok(Some(decoded));
                }
            } else {
                return Ok(None);
            }
        }
    }

    fn scale_factor(&self) -> f32 {
        self.dpi.factor()
    }

    fn set_clipboard_text(&mut self, text: &str) -> Result<()> {
        self.clipboard
            .set_text(&mut self.stream, self.window_id, text)
    }

    fn clipboard_text(&mut self) -> Result<Option<String>> {
        self.clipboard
            .request_text(&mut self.stream, self.window_id)?;
        let deadline = Instant::now() + CLIPBOARD_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return Err(Error::new("clipboard request timed out"));
            }
            let Some(event) = self.read_event(remaining)? else {
                return Err(Error::new("clipboard request timed out"));
            };
            if self.clipboard.is_notify(self.window_id, &event) {
                let (text, unrelated_events) = self
                    .clipboard
                    .read_notified_text(&mut self.stream, &event)?;
                for event in unrelated_events {
                    if let Some(event) = self.handle_event(event)? {
                        if event == PlatformEvent::CloseRequested {
                            return Err(Error::new(
                                "the window closed during the clipboard request",
                            ));
                        }
                        self.queue_pending(event)?;
                    }
                }
                return Ok(text);
            }
            if let Some(event) = self.handle_event(event)? {
                if event == PlatformEvent::CloseRequested {
                    return Err(Error::new("the window closed during the clipboard request"));
                }
                self.queue_pending(event)?;
            }
        }
    }
}

fn display_socket_number(display: &str) -> Result<&str> {
    let local = display
        .strip_prefix("unix:")
        .or_else(|| display.strip_prefix(':'))
        .ok_or_else(|| Error::new("Only local X11 displays are supported."))?;
    let number = local.split('.').next().unwrap_or_default();
    if number.is_empty() || number.len() > 10 || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Error::new("the X11 display number is invalid"));
    }
    Ok(number)
}

fn allocate_resource_id(setup: SetupInfo) -> Result<u32> {
    let first_available_bit = setup.resource_id_mask & setup.resource_id_mask.wrapping_neg();
    if first_available_bit == 0 || first_available_bit & setup.resource_id_base != 0 {
        return Err(Error::new("the X11 server provided no window resource IDs"));
    }
    Ok(setup.resource_id_base | first_available_bit)
}

fn estimate_dpi(setup: SetupInfo) -> DpiScale {
    let dpi = if setup.width_millimeters == 0 {
        96
    } else {
        ((u32::from(setup.width_pixels) * 25_400 / u32::from(setup.width_millimeters) + 500) / 1000)
            .max(1)
    };
    DpiScale::from_dpi(dpi)
}

#[cfg(test)]
mod tests {
    use super::{allocate_resource_id, display_socket_number, estimate_dpi, X11Window};
    use crate::platform::dpi::DpiScale;
    use crate::platform::linux::x11_wire::SetupInfo;
    use crate::platform::{Window, WindowConfig};

    #[test]
    fn accepts_local_display_forms_only() {
        assert_eq!(display_socket_number(":2.0").expect("local display"), "2");
        assert_eq!(display_socket_number("unix:3").expect("local display"), "3");
        assert!(display_socket_number("remote:0").is_err());
    }

    #[test]
    fn selects_resource_and_estimates_display_scale() {
        let setup = SetupInfo {
            root_window: 1,
            resource_id_base: 0x200000,
            resource_id_mask: 0x1fffff,
            width_pixels: 1920,
            height_pixels: 1080,
            width_millimeters: 510,
            height_millimeters: 287,
        };
        assert_eq!(allocate_resource_id(setup).expect("resource id"), 0x200001);
        assert_eq!(estimate_dpi(setup), DpiScale::from_dpi(96));
    }

    #[test]
    fn x11_clipboard_roundtrip_if_explicitly_enabled() {
        if std::env::var_os("LOCALCODE_TEST_X11").is_none() {
            return;
        }
        let mut window = X11Window::open(WindowConfig::default()).expect("open test X11 window");
        window
            .set_clipboard_text("localcode clipboard test")
            .expect("take X11 clipboard ownership");
        assert_eq!(
            window.clipboard_text().expect("read X11 clipboard"),
            Some("localcode clipboard test".to_owned())
        );
    }
}
