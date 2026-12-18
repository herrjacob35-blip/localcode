// SPDX-License-Identifier: Apache-2.0
//! Ordered text selection range.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Selection {
    pub anchor: usize,
    pub head: usize,
}

impl Selection {
    pub const fn collapsed(offset: usize) -> Self {
        Self {
            anchor: offset,
            head: offset,
        }
    }
    pub const fn range(anchor: usize, head: usize) -> Self {
        Self { anchor, head }
    }
    pub const fn start(self) -> usize {
        if self.anchor < self.head {
            self.anchor
        } else {
            self.head
        }
    }
    pub const fn end(self) -> usize {
        if self.anchor > self.head {
            self.anchor
        } else {
            self.head
        }
    }
    pub const fn is_collapsed(self) -> bool {
        self.anchor == self.head
    }
}
