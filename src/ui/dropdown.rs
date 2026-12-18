// SPDX-License-Identifier: Apache-2.0
//! Small bounded single-selection dropdown.

use crate::gfx::geometry::Rect;

use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct Dropdown {
    pub id: WidgetId,
    pub choices: Vec<String>,
    pub selected: usize,
    pub bounds: Rect,
    pub open: bool,
}

impl Dropdown {
    pub fn new(id: WidgetId, choices: Vec<String>, bounds: Rect) -> Self {
        Self {
            id,
            choices,
            selected: 0,
            bounds,
            open: false,
        }
    }
    pub fn select_next(&mut self) {
        if !self.choices.is_empty() {
            self.selected = (self.selected + 1) % self.choices.len();
        }
    }
}

impl Widget for Dropdown {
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
            UiEvent::Key {
                pressed: true,
                code: 32 | 40,
                ..
            } => {
                self.open = !self.open;
                if self.open {
                    self.select_next();
                }
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 38,
                ..
            } => {
                if !self.choices.is_empty() {
                    self.selected = if self.selected == 0 {
                        self.choices.len() - 1
                    } else {
                        self.selected - 1
                    };
                }
                true
            }
            _ => false,
        }
    }
}
