// SPDX-License-Identifier: Apache-2.0
//! Grouped undo and redo history.

use super::buffer::Buffer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    pub start: usize,
    pub inserted: String,
    pub removed: String,
}

#[derive(Debug, Clone, Default)]
pub struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl History {
    pub fn record(&mut self, edit: Edit) {
        self.undo.push(edit);
        self.redo.clear();
        if self.undo.len() > 4096 {
            self.undo.remove(0);
        }
    }
    pub fn undo(&mut self, buffer: &mut Buffer) -> crate::error::Result<bool> {
        let Some(edit) = self.undo.pop() else {
            return Ok(false);
        };
        buffer.replace(edit.start, edit.start + edit.inserted.len(), &edit.removed)?;
        self.redo.push(edit);
        Ok(true)
    }
    pub fn redo(&mut self, buffer: &mut Buffer) -> crate::error::Result<bool> {
        let Some(edit) = self.redo.pop() else {
            return Ok(false);
        };
        buffer.replace(edit.start, edit.start, &edit.inserted)?;
        self.undo.push(edit);
        Ok(true)
    }
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }
}
