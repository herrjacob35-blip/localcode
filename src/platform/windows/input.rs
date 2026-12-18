// SPDX-License-Identifier: Apache-2.0
//! Translation of Win32 keyboard, pointer, size, and paint messages.

use crate::platform::event::PlatformEvent;

const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000f;
const WM_KEYDOWN: u32 = 0x0100;
const WM_KEYUP: u32 = 0x0101;
const WM_CHAR: u32 = 0x0102;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_RBUTTONDOWN: u32 = 0x0204;
const WM_RBUTTONUP: u32 = 0x0205;
const WM_MBUTTONDOWN: u32 = 0x0207;
const WM_MBUTTONUP: u32 = 0x0208;

/// Converts one relevant Win32 message into a platform-neutral event.
pub fn decode_message(message: u32, wparam: usize, lparam: isize) -> Option<PlatformEvent> {
    match message {
        WM_SIZE => {
            let size = lparam as u32;
            Some(PlatformEvent::Resized {
                width: size & 0xffff,
                height: size >> 16,
            })
        }
        WM_KEYDOWN | WM_KEYUP => Some(PlatformEvent::Key {
            code: wparam as u32,
            pressed: message == WM_KEYDOWN,
        }),
        WM_CHAR => Some(PlatformEvent::TextInput {
            utf16_code_unit: wparam as u16,
        }),
        WM_MOUSEMOVE => {
            let coordinates = lparam as u32;
            Some(PlatformEvent::MouseMoved {
                x: i32::from(coordinates as u16 as i16),
                y: i32::from((coordinates >> 16) as u16 as i16),
            })
        }
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_RBUTTONUP | WM_MBUTTONDOWN
        | WM_MBUTTONUP => {
            let coordinates = lparam as u32;
            let button = match message {
                WM_LBUTTONDOWN | WM_LBUTTONUP => 1,
                WM_MBUTTONDOWN | WM_MBUTTONUP => 2,
                _ => 3,
            };
            Some(PlatformEvent::MouseButton {
                button,
                pressed: matches!(message, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN),
                x: i32::from(coordinates as u16 as i16),
                y: i32::from((coordinates >> 16) as u16 as i16),
            })
        }
        WM_PAINT => Some(PlatformEvent::RedrawRequested),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::decode_message;
    use crate::platform::event::PlatformEvent;

    #[test]
    fn decodes_unicode_units_and_signed_mouse_coordinates() {
        assert_eq!(
            decode_message(0x0102, u32::from(b'a') as usize, 0),
            Some(PlatformEvent::TextInput {
                utf16_code_unit: u16::from(b'a')
            })
        );
        assert_eq!(
            decode_message(
                0x0200,
                0,
                (-2_i16 as u16 as u32 | ((3_u16 as u32) << 16)) as isize
            ),
            Some(PlatformEvent::MouseMoved { x: -2, y: 3 })
        );
    }
}
