// SPDX-License-Identifier: Apache-2.0
//! Keyboard-selectable string list.

use crate::gfx::geometry::Rect;

use super::scroll::Scroll;
use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct List {
    pub id: WidgetId,
    pub items: Vec<String>,
    pub selected: Option<usize>,
    pub bounds: Rect,
    pub row_height: u32,
    pub scroll: Scroll,
}

impl List {
    pub fn new(id: WidgetId, items: Vec<String>, bounds: Rect) -> Self {
        let row_height = 20;
        let selected = if items.is_empty() { None } else { Some(0) };
        let extent = items
            .len()
            .saturating_mul(row_height as usize)
            .min(u32::MAX as usize) as u32;
        Self {
            id,
            items,
            selected,
            bounds,
            row_height,
            scroll: Scroll::new(bounds.height, extent),
        }
    }
    pub fn move_selection(&mut self, delta: i32) {
        if self.items.is_empty() {
            self.selected = None;
            return;
        }
        let index = self.selected.unwrap_or(0) as i32;
        let next = (index + delta).clamp(0, self.items.len().saturating_sub(1) as i32) as usize;
        self.selected = Some(next);
        let row = next as u32 * self.row_height;
        if row < self.scroll.offset {
            self.scroll.scroll_to(row);
        }
        if row + self.row_height > self.scroll.offset + self.scroll.viewport {
            self.scroll
                .scroll_to(row + self.row_height - self.scroll.viewport);
        }
    }
}

impl Widget for List {
    fn id(&self) -> WidgetId {
        self.id
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
        self.scroll.set_viewport(bounds.height);
    }
    fn is_focusable(&self) -> bool {
        true
    }
    fn handle_event(&mut self, event: UiEvent) -> bool {
        match event {
            UiEvent::Key {
                pressed: true,
                code: 38,
                ..
            } => {
                self.move_selection(-1);
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 40,
                ..
            } => {
                self.move_selection(1);
                true
            }
            _ => false,
        }
    }
}
