// SPDX-License-Identifier: Apache-2.0
//! Collapsible tree with depth metadata.

use crate::gfx::geometry::Rect;

use super::scroll::Scroll;
use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct TreeView {
    pub id: WidgetId,
    pub labels: Vec<(String, u32)>,
    pub expanded: Vec<bool>,
    pub selected: usize,
    pub bounds: Rect,
    pub scroll: Scroll,
}

impl TreeView {
    pub fn new(id: WidgetId, labels: Vec<(String, u32)>, bounds: Rect) -> Self {
        let count = labels.len();
        Self {
            id,
            labels,
            expanded: vec![true; count],
            selected: 0,
            bounds,
            scroll: Scroll::new(bounds.height, count.saturating_mul(20) as u32),
        }
    }
    pub fn toggle_selected(&mut self) {
        if let Some(expanded) = self.expanded.get_mut(self.selected) {
            *expanded = !*expanded;
        }
    }
}

impl Widget for TreeView {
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
            } if self.selected > 0 => {
                self.selected -= 1;
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 40,
                ..
            } if self.selected + 1 < self.labels.len() => {
                self.selected += 1;
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 32,
                ..
            } => {
                self.toggle_selected();
                true
            }
            _ => false,
        }
    }
}
