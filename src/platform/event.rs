// SPDX-License-Identifier: Apache-2.0
//! Platform-neutral events emitted by native windows.

/// Input or lifecycle event received from the operating system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformEvent {
    /// The window needs its contents redrawn.
    RedrawRequested,
    /// The drawable client area changed size.
    Resized { width: u32, height: u32 },
    /// A native key was pressed or released.
    Key { code: u32, pressed: bool },
    /// One UTF-16 code unit from the operating system text-input path.
    TextInput { utf16_code_unit: u16 },
    /// A mouse button was pressed or released.
    MouseButton {
        button: u8,
        pressed: bool,
        x: i32,
        y: i32,
    },
    /// The mouse pointer moved within the window.
    MouseMoved { x: i32, y: i32 },
    /// The native window is closing.
    CloseRequested,
}

#[cfg(test)]
mod tests {
    use super::PlatformEvent;

    #[test]
    fn events_retain_payload_and_kind() {
        assert_eq!(
            PlatformEvent::Resized {
                width: 800,
                height: 600
            },
            PlatformEvent::Resized {
                width: 800,
                height: 600
            }
        );
        assert_ne!(
            PlatformEvent::TextInput {
                utf16_code_unit: b'a' as u16
            },
            PlatformEvent::Key {
                code: b'a' as u32,
                pressed: true
            }
        );
    }
}
