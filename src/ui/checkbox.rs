// SPDX-License-Identifier: Apache-2.0
//! Toggle checkbox.

use crate::gfx::geometry::Rect;

use super::hit_test;
use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct Checkbox {
    pub id: WidgetId,
    pub label: String,
    pub bounds: Rect,
    pub checked: bool,
}

impl Checkbox {
    pub fn new(id: WidgetId, label: impl Into<String>, bounds: Rect) -> Self {
        Self {
            id,
            label: label.into(),
            bounds,
            checked: false,
        }
    }
    pub fn toggle(&mut self) {
        self.checked = !self.checked;
    }
}

impl Widget for Checkbox {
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
            UiEvent::MouseButton {
                pressed: true,
                x,
                y,
                ..
            } if hit_test::contains(self.bounds, x, y) => {
                self.toggle();
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 32,
                ..
            } => {
                self.toggle();
                true
            }
            _ => false,
        }
    }
}
