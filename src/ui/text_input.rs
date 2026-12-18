// SPDX-License-Identifier: Apache-2.0
//! Single-line bounded text input.

use crate::gfx::geometry::Rect;

use super::widget::{UiEvent, Widget, WidgetId};

#[derive(Debug, Clone)]
pub struct TextInput {
    pub id: WidgetId,
    pub text: String,
    pub bounds: Rect,
    pub cursor: usize,
    pub max_chars: usize,
}

impl TextInput {
    pub fn new(id: WidgetId, bounds: Rect, max_chars: usize) -> Self {
        Self {
            id,
            text: String::new(),
            bounds,
            cursor: 0,
            max_chars: max_chars.min(65536),
        }
    }
    pub fn set_text(&mut self, text: impl Into<String>) {
        let mut text = text.into();
        text.truncate(self.max_chars);
        self.text = text;
        self.cursor = self.text.len();
    }
    fn insert(&mut self, code_unit: u16) {
        if let Some(character) = char::from_u32(u32::from(code_unit)) {
            if character.is_control() {
                return;
            }
            if self.text.len() >= self.max_chars {
                return;
            }
            self.text.insert(self.cursor, character);
            self.cursor = self.cursor.saturating_add(character.len_utf8());
        }
    }
}

impl Widget for TextInput {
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
            UiEvent::Text { code_unit } => {
                self.insert(code_unit);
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
                }
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 37,
                ..
            } => {
                self.cursor = self.cursor.saturating_sub(1).min(self.text.len());
                true
            }
            UiEvent::Key {
                pressed: true,
                code: 39,
                ..
            } => {
                self.cursor = (self.cursor + 1).min(self.text.len());
                true
            }
            _ => false,
        }
    }
}
