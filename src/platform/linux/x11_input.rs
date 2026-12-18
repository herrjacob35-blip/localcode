// SPDX-License-Identifier: Apache-2.0
//! Translation of core X11 input and lifecycle packets to platform events.

use crate::platform::event::PlatformEvent;

/// Decoded user-facing event and any window state change carried by an X11 packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedEvent {
    /// Normalized event, if the packet is exposed to the application.
    pub event: Option<PlatformEvent>,
    /// New client size from ConfigureNotify.
    pub size: Option<(u32, u32)>,
    /// Whether this event closes the native window.
    pub closed: bool,
}

/// Decodes the supported fixed-size core events from the local X server.
pub fn decode_event(event: &[u8; 32], wm_protocols_atom: u32, wm_delete_atom: u32) -> DecodedEvent {
    let response_type = event[0] & 0x7f;
    let no_state_change = |event| DecodedEvent {
        event: Some(event),
        size: None,
        closed: false,
    };
    match response_type {
        2 => no_state_change(PlatformEvent::Key {
            code: u32::from(event[1]),
            pressed: true,
        }),
        3 => no_state_change(PlatformEvent::Key {
            code: u32::from(event[1]),
            pressed: false,
        }),
        4 | 5 => no_state_change(PlatformEvent::MouseButton {
            button: event[1],
            pressed: response_type == 4,
            x: i32::from(i16::from_le_bytes([event[24], event[25]])),
            y: i32::from(i16::from_le_bytes([event[26], event[27]])),
        }),
        6 => no_state_change(PlatformEvent::MouseMoved {
            x: i32::from(i16::from_le_bytes([event[24], event[25]])),
            y: i32::from(i16::from_le_bytes([event[26], event[27]])),
        }),
        12 => no_state_change(PlatformEvent::RedrawRequested),
        17 => DecodedEvent {
            event: Some(PlatformEvent::CloseRequested),
            size: None,
            closed: true,
        },
        22 => {
            let width = u32::from(u16::from_le_bytes([event[16], event[17]]));
            let height = u32::from(u16::from_le_bytes([event[18], event[19]]));
            DecodedEvent {
                event: Some(PlatformEvent::Resized { width, height }),
                size: Some((width, height)),
                closed: false,
            }
        }
        33 if event[1] == 32
            && read_u32(event, 8) == wm_protocols_atom
            && read_u32(event, 12) == wm_delete_atom =>
        {
            DecodedEvent {
                event: Some(PlatformEvent::CloseRequested),
                size: None,
                closed: true,
            }
        }
        _ => DecodedEvent {
            event: None,
            size: None,
            closed: false,
        },
    }
}

fn read_u32(bytes: &[u8; 32], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

#[cfg(test)]
mod tests {
    use super::decode_event;
    use crate::platform::event::PlatformEvent;

    #[test]
    fn decodes_resize_and_wm_close_packets() {
        let mut resize = [0; 32];
        resize[0] = 22;
        resize[16..18].copy_from_slice(&800_u16.to_le_bytes());
        resize[18..20].copy_from_slice(&600_u16.to_le_bytes());
        let decoded = decode_event(&resize, 10, 11);
        assert_eq!(decoded.size, Some((800, 600)));
        assert_eq!(
            decoded.event,
            Some(PlatformEvent::Resized {
                width: 800,
                height: 600
            })
        );

        let mut close = [0; 32];
        close[0] = 33;
        close[1] = 32;
        close[8..12].copy_from_slice(&10_u32.to_le_bytes());
        close[12..16].copy_from_slice(&11_u32.to_le_bytes());
        assert!(decode_event(&close, 10, 11).closed);
    }
}
