// SPDX-License-Identifier: Apache-2.0
//! Scrollable multi-line text area.

use crate::gfx::geometry::Rect;

use super::scroll::Scroll;
use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct TextArea {
    pub id: WidgetId,
    pub text: String,
    pub bounds: Rect,
    pub cursor: usize,
    pub scroll: Scroll,
    pub max_chars: usize,
}

impl TextArea {
    pub fn new(id: WidgetId, bounds: Rect, max_chars: usize) -> Self {
        let height = bounds.height;
        Self {
            id,
            text: String::new(),
            bounds,
            cursor: 0,
            scroll: Scroll::new(height, 0),
            max_chars: max_chars.min(65536),
        }
    }
    pub fn set_text(&mut self, text: impl Into<String>) {
        let mut text = text.into();
        text.truncate(self.max_chars);
        self.cursor = text.len();
        self.text = text;
        self.scroll
            .set_extent(self.text.lines().count().max(1) as u32 * 16);
    }
}

impl Widget for TextArea {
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
            UiEvent::Text { code_unit } => {
                if let Some(character) = char::from_u32(u32::from(code_unit)) {
                    if self.text.len() < self.max_chars {
                        self.text.insert(self.cursor, character);
                        self.cursor = self.cursor.saturating_add(character.len_utf8());
                        self.scroll
                            .set_extent(self.text.lines().count().max(1) as u32 * 16);
                        return true;
                    }
                }
                false
            }
            UiEvent::Key {
                pressed: true,
                code: 38,
                ..
            } => {
                self.scroll.scroll_by(-16);
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 40,
                ..
            } => {
                self.scroll.scroll_by(16);
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 8,
                ..
            } => {
                if self.cursor > 0 {
                    let start = self.text[..self.cursor]
                        .char_indices()
                        .next_back()
                        .map_or(0, |(index, _)| index);
                    self.text.remove(start);
                    self.cursor = start;
                    return true;
                }
                false
            }
            _ => false,
        }
    }
}
