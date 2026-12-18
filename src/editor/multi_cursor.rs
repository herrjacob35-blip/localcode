// SPDX-License-Identifier: Apache-2.0
//! Bounded set of independent cursors and selections.

use super::cursor::Cursor;
use super::selection::Selection;

#[derive(Debug, Clone, Default)]
pub struct MultiCursor {
    pub cursors: Vec<Cursor>,
    pub selections: Vec<Selection>,
}

impl MultiCursor {
    pub fn new(primary: usize) -> Self {
        Self {
            cursors: vec![Cursor::new(primary)],
            selections: vec![Selection::collapsed(primary)],
        }
    }
    pub fn add(&mut self, offset: usize) {
        if self.cursors.len() >= 64 {
            return;
        }
        if self.cursors.iter().any(|cursor| cursor.offset == offset) {
            return;
        }
        self.cursors.push(Cursor::new(offset));
        self.selections.push(Selection::collapsed(offset));
    }
    pub fn clamp(&mut self, len: usize) {
        for cursor in &mut self.cursors {
            cursor.clamp(len);
        }
    }
}
