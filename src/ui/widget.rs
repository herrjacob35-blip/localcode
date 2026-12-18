// SPDX-License-Identifier: Apache-2.0
//! Base widget contract and interaction events.

use crate::gfx::geometry::Rect;
use crate::platform::PlatformEvent;

/// Stable widget identifier used by focus and hit-testing.
pub type WidgetId = u32;

/// Events that widgets can consume.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiEvent {
    /// A key was pressed or released.
    Key { code: u32, pressed: bool },
    /// A UTF-16 text input unit was received.
    Text { code_unit: u16 },
    /// A mouse button state changed.
    MouseButton {
        button: u8,
        pressed: bool,
        x: i32,
        y: i32,
    },
    /// The mouse moved.
    MouseMove { x: i32, y: i32 },
}

impl From<PlatformEvent> for Option<UiEvent> {
    fn from(event: PlatformEvent) -> Self {
        match event {
            PlatformEvent::Key { code, pressed } => Some(UiEvent::Key { code, pressed }),
            PlatformEvent::TextInput { utf16_code_unit } => Some(UiEvent::Text {
                code_unit: utf16_code_unit,
            }),
            PlatformEvent::MouseButton {
                button,
                pressed,
                x,
                y,
            } => Some(UiEvent::MouseButton {
                button,
                pressed,
                x,
                y,
            }),
            PlatformEvent::MouseMoved { x, y } => Some(UiEvent::MouseMove { x, y }),
            _ => None,
        }
    }
}

/// Trait implemented by all toolkit widgets.
pub trait Widget {
    /// Returns the widget's stable id.
    fn id(&self) -> WidgetId;
    /// Returns the widget's current bounds.
    fn bounds(&self) -> Rect;
    /// Repositions and resizes the widget.
    fn set_bounds(&mut self, bounds: Rect);
    /// Reports whether the widget can receive keyboard focus.
    fn is_focusable(&self) -> bool {
        false
    }
    /// Sends an interaction event to the widget.
    fn handle_event(&mut self, event: UiEvent) -> bool;
}
