// SPDX-License-Identifier: Apache-2.0
//! Pressable button.

use crate::gfx::geometry::Rect;

use super::hit_test;
use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct Button {
    pub id: WidgetId,
    pub label: String,
    pub bounds: Rect,
    pub pressed: bool,
    pub hovered: bool,
}

impl Button {
    pub fn new(id: WidgetId, label: impl Into<String>, bounds: Rect) -> Self {
        Self {
            id,
            label: label.into(),
            bounds,
            pressed: false,
            hovered: false,
        }
    }
}

impl Widget for Button {
    fn id(&self) -> WidgetId {
        self.id
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
    }
    fn is_focusable(&self) -> bool {
        true
    }
    fn handle_event(&mut self, event: UiEvent) -> bool {
        match event {
            UiEvent::MouseMove { x, y } => {
                self.hovered = hit_test::contains(self.bounds, x, y);
                false
            }
            UiEvent::MouseButton { pressed, x, y, .. } => {
                self.pressed = pressed && hit_test::contains(self.bounds, x, y);
                self.pressed
            }
            UiEvent::Key {
                pressed: true,
                code: 13 | 32,
                ..
            } => {
                self.pressed = true;
                true
            }
            _ => false,
        }
    }
}
