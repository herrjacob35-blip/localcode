// SPDX-License-Identifier: Apache-2.0
//! Modal dialog state.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone)]
pub struct Dialog {
    pub title: String,
    pub bounds: Rect,
    pub open: bool,
}

impl Dialog {
    pub fn new(title: impl Into<String>, bounds: Rect) -> Self {
        Self {
            title: title.into(),
            bounds,
            open: false,
        }
    }
    pub fn open(&mut self) {
        self.open = true;
    }
    pub fn close(&mut self) {
        self.open = false;
    }
}
