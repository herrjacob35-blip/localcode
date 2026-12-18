// SPDX-License-Identifier: Apache-2.0
//! Horizontal tab strip.

use crate::gfx::geometry::Rect;

use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct Tabs {
    pub id: WidgetId,
    pub labels: Vec<String>,
    pub selected: usize,
    pub bounds: Rect,
}

impl Tabs {
    pub fn new(id: WidgetId, labels: Vec<String>, bounds: Rect) -> Self {
        Self {
            id,
            labels,
            selected: 0,
            bounds,
        }
    }
    pub fn select_next(&mut self) {
        if !self.labels.is_empty() {
            self.selected = (self.selected + 1) % self.labels.len();
        }
    }
    pub fn select_previous(&mut self) {
        if !self.labels.is_empty() {
            self.selected = if self.selected == 0 {
                self.labels.len() - 1
            } else {
                self.selected - 1
            };
        }
    }
}

impl Widget for Tabs {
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
                code: 37,
                ..
            } => {
                self.select_previous();
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 39,
                ..
            } => {
                self.select_next();
                true
            }
            _ => false,
        }
    }
}
