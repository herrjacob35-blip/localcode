// SPDX-License-Identifier: Apache-2.0
//! Static text label.

use crate::gfx::geometry::Rect;

use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct Label {
    pub id: WidgetId,
    pub text: String,
    pub bounds: Rect,
}

impl Label {
    pub fn new(id: WidgetId, text: impl Into<String>, bounds: Rect) -> Self {
        Self {
            id,
            text: text.into(),
            bounds,
        }
    }
}

impl Widget for Label {
    fn id(&self) -> WidgetId {
        self.id
    }
    fn bounds(&self) -> Rect {
        self.bounds
    }
    fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = bounds;
    }
    fn handle_event(&mut self, _event: UiEvent) -> bool {
        false
    }
}
