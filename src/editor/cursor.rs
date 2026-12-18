// SPDX-License-Identifier: Apache-2.0
//! A UTF-8 byte-offset cursor.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cursor {
    pub offset: usize,
    pub preferred_column: Option<usize>,
}

impl Cursor {
    pub const fn new(offset: usize) -> Self {
        Self {
            offset,
            preferred_column: None,
        }
    }
    pub fn clamp(&mut self, len: usize) {
        self.offset = self.offset.min(len);
    }
}
