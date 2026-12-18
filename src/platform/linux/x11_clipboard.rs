// SPDX-License-Identifier: Apache-2.0
//! Plain-text CLIPBOARD selection support for the local X11 connection.

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

use crate::error::{Error, Result};
use crate::platform::clipboard::{validate_text, MAX_CLIPBOARD_BYTES};

use super::x11_atoms::{self, put_u32};
use super::x11_wire::{self, intern_atom};

const SELECTION_REQUEST: u8 = 30;
const SELECTION_NOTIFY: u8 = 31;
const ATOM: u32 = 4;

/// Handles text clipboard ownership and conversion requests for one X11 window.
pub struct X11Clipboard {
    selection_atom: u32,
    utf8_atom: u32,
    targets_atom: u32,
    property_atom: u32,
    text: Option<Vec<u8>>,
}

impl X11Clipboard {
    /// Resolves the atoms required for standard X11 clipboard transfers.
    pub fn new(stream: &mut UnixStream) -> Result<Self> {
        Ok(Self {
            selection_atom: intern_atom(stream, "CLIPBOARD")?,
            utf8_atom: intern_atom(stream, "UTF8_STRING")?,
            targets_atom: intern_atom(stream, "TARGETS")?,
            property_atom: intern_atom(stream, "LOCALCODE_CLIPBOARD")?,
            text: None,
        })
    }

    /// Takes clipboard ownership and stores bounded UTF-8 text for later requests.
    pub fn set_text(&mut self, stream: &mut UnixStream, window: u32, text: &str) -> Result<()> {
        validate_text(text)?;
        let mut request = Vec::with_capacity(16);
        request.extend_from_slice(&[22, 0, 4, 0]);
        put_u32(&mut request, window);
        put_u32(&mut request, self.selection_atom);
        put_u32(&mut request, 0);
        x11_wire::send_request(stream, &request)?;
        stream
            .flush()
            .map_err(|error| Error::from(error).context("could not update the X11 clipboard"))?;
        self.text = Some(text.as_bytes().to_vec());
        Ok(())
    }

    /// Serves one SelectionRequest; returns `false` for unrelated X11 events.
    pub fn serve_request(&self, stream: &mut UnixStream, event: &[u8; 32]) -> Result<bool> {
        if event[0] & 0x7f != SELECTION_REQUEST {
            return Ok(false);
        }
        let requestor = read_u32(event, 12);
        let selection = read_u32(event, 16);
        let target = read_u32(event, 20);
        let requested_property = read_u32(event, 24);
        let property = if requested_property == 0 {
            target
        } else {
            requested_property
        };
        let mut reply_property = 0;
        if selection == self.selection_atom && requestor != 0 {
            if target == self.targets_atom {
                let mut supported = Vec::with_capacity(8);
                put_u32(&mut supported, self.targets_atom);
                put_u32(&mut supported, self.utf8_atom);
                x11_atoms::change_property(stream, requestor, property, ATOM, 32, &supported)?;
                reply_property = property;
            } else if target == self.utf8_atom {
                if let Some(text) = &self.text {
                    x11_atoms::change_property(
                        stream,
                        requestor,
                        property,
                        self.utf8_atom,
                        8,
                        text,
                    )?;
                    reply_property = property;
                }
            }
        }
        send_selection_notify(
            stream,
            requestor,
            selection,
            target,
            reply_property,
            read_u32(event, 4),
        )?;
        Ok(true)
    }

    /// Requests UTF-8 clipboard contents from the current X11 selection owner.
    pub fn request_text(&self, stream: &mut UnixStream, window: u32) -> Result<()> {
        let mut request = Vec::with_capacity(24);
        request.extend_from_slice(&[24, 0, 6, 0]);
        put_u32(&mut request, window);
        put_u32(&mut request, self.selection_atom);
        put_u32(&mut request, self.utf8_atom);
        put_u32(&mut request, self.property_atom);
        put_u32(&mut request, 0);
        x11_wire::send_request(stream, &request)?;
        stream
            .flush()
            .map_err(|error| Error::from(error).context("could not request X11 clipboard text"))
    }

    /// Returns whether an event is the reply to this window's clipboard request.
    pub fn is_notify(&self, window: u32, event: &[u8; 32]) -> bool {
        event[0] & 0x7f == SELECTION_NOTIFY
            && read_u32(event, 8) == window
            && read_u32(event, 12) == self.selection_atom
            && read_u32(event, 16) == self.utf8_atom
    }

    /// Reads and validates the property named in a SelectionNotify event.
    pub fn read_notified_text(
        &self,
        stream: &mut UnixStream,
        event: &[u8; 32],
    ) -> Result<(Option<String>, Vec<[u8; 32]>)> {
        let property = read_u32(event, 20);
        if property == 0 {
            return Ok((None, Vec::new()));
        }
        let mut request = Vec::with_capacity(24);
        request.extend_from_slice(&[20, 1, 6, 0]);
        put_u32(&mut request, read_u32(event, 8));
        put_u32(&mut request, property);
        put_u32(&mut request, 0);
        put_u32(&mut request, 0);
        put_u32(
            &mut request,
            u32::try_from(MAX_CLIPBOARD_BYTES / 4)
                .map_err(|_| Error::new("clipboard size limit is invalid"))?,
        );
        x11_wire::send_request(stream, &request)?;
        stream
            .flush()
            .map_err(|error| Error::from(error).context("could not read X11 clipboard text"))?;

        let mut unrelated_events = Vec::new();
        let mut reply = [0_u8; 32];
        loop {
            stream.read_exact(&mut reply).map_err(|error| {
                Error::from(error).context("the X11 clipboard reply was incomplete")
            })?;
            if reply[0] == 1 {
                break;
            }
            if reply[0] == 0 {
                return Err(Error::new(
                    "the X11 server rejected the clipboard property request",
                ));
            }
            if unrelated_events.len() == 128 {
                return Err(Error::new(
                    "too many X11 events arrived during clipboard access",
                ));
            }
            unrelated_events.push(reply);
        }
        if reply[1] != 8 || read_u32(&reply, 8) != self.utf8_atom {
            return Err(Error::new(
                "the X11 clipboard returned an unsupported text format",
            ));
        }
        let value_len = usize::try_from(read_u32(&reply, 16))
            .map_err(|_| Error::new("the X11 clipboard payload is too large"))?;
        let bytes_after = read_u32(&reply, 12);
        let reply_words =
            usize::try_from(u32::from_le_bytes([reply[4], reply[5], reply[6], reply[7]]))
                .map_err(|_| Error::new("the X11 clipboard reply is too large"))?;
        let reply_len = reply_words
            .checked_mul(4)
            .ok_or_else(|| Error::new("the X11 clipboard reply is too large"))?;
        if value_len > MAX_CLIPBOARD_BYTES
            || bytes_after != 0
            || reply_len < value_len
            || reply_len > ((MAX_CLIPBOARD_BYTES + 3) & !3)
        {
            return Err(Error::new(
                "the X11 clipboard payload exceeds the size limit",
            ));
        }
        let mut body = vec![0; reply_len];
        stream.read_exact(&mut body).map_err(|error| {
            Error::from(error).context("the X11 clipboard payload was incomplete")
        })?;
        let text = String::from_utf8(body[..value_len].to_vec())
            .map(Some)
            .map_err(|_| Error::new("the X11 clipboard contains invalid UTF-8 text"))?;
        Ok((text, unrelated_events))
    }
}

fn send_selection_notify(
    stream: &mut UnixStream,
    requestor: u32,
    selection: u32,
    target: u32,
    property: u32,
    time: u32,
) -> Result<()> {
    let mut event = [0_u8; 32];
    event[0] = SELECTION_NOTIFY;
    event[4..8].copy_from_slice(&time.to_le_bytes());
    event[8..12].copy_from_slice(&requestor.to_le_bytes());
    event[12..16].copy_from_slice(&selection.to_le_bytes());
    event[16..20].copy_from_slice(&target.to_le_bytes());
    event[20..24].copy_from_slice(&property.to_le_bytes());
    let mut request = Vec::with_capacity(44);
    request.extend_from_slice(&[25, 0, 11, 0]);
    put_u32(&mut request, requestor);
    put_u32(&mut request, 0);
    request.extend_from_slice(&event);
    x11_wire::send_request(stream, &request)
}

fn read_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[cfg(test)]
mod tests {
    use super::{read_u32, X11Clipboard, SELECTION_NOTIFY};
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;
    use std::thread;

    #[test]
    fn identifies_only_its_clipboard_reply() {
        let event = {
            let mut value = [0; 32];
            value[0] = SELECTION_NOTIFY;
            value[8..12].copy_from_slice(&3_u32.to_le_bytes());
            value[12..16].copy_from_slice(&4_u32.to_le_bytes());
            value[16..20].copy_from_slice(&5_u32.to_le_bytes());
            value
        };
        assert_eq!(read_u32(&event, 8), 3);
        let clipboard = X11Clipboard {
            selection_atom: 4,
            utf8_atom: 5,
            targets_atom: 6,
            property_atom: 7,
            text: None,
        };
        assert!(clipboard.is_notify(3, &event));
        assert!(!clipboard.is_notify(9, &event));
    }

    #[test]
    fn reads_bounded_utf8_property_and_preserves_interleaved_events() {
        let (mut client, mut server) = UnixStream::pair().expect("socket pair");
        let server_thread = thread::spawn(move || {
            let mut request = [0; 24];
            server
                .read_exact(&mut request)
                .expect("GetProperty request");
            assert_eq!(request[0], 20);
            let mut unrelated = [0; 32];
            unrelated[0] = 12;
            server.write_all(&unrelated).expect("interleaved event");
            let mut reply = [0; 32];
            reply[0] = 1;
            reply[1] = 8;
            reply[4..8].copy_from_slice(&2_u32.to_le_bytes());
            reply[8..12].copy_from_slice(&5_u32.to_le_bytes());
            reply[16..20].copy_from_slice(&5_u32.to_le_bytes());
            server.write_all(&reply).expect("property reply");
            server.write_all(b"hello\0\0\0").expect("property bytes");
        });
        let clipboard = X11Clipboard {
            selection_atom: 4,
            utf8_atom: 5,
            targets_atom: 6,
            property_atom: 7,
            text: None,
        };
        let mut selection_notify = [0; 32];
        selection_notify[0] = SELECTION_NOTIFY;
        selection_notify[20..24].copy_from_slice(&11_u32.to_le_bytes());
        let (text, events) = clipboard
            .read_notified_text(&mut client, &selection_notify)
            .expect("clipboard property");
        server_thread.join().expect("server thread");
        assert_eq!(text.as_deref(), Some("hello"));
        assert_eq!(events[0][0], 12);
    }
}
