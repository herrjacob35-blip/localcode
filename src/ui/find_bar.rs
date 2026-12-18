// SPDX-License-Identifier: Apache-2.0
//! Find-and-replace input state.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone)]
pub struct FindBar {
    pub bounds: Rect,
    pub find: String,
    pub replace: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub open: bool,
}

impl FindBar {
    pub fn new(bounds: Rect) -> Self {
        Self {
            bounds,
            find: String::new(),
            replace: String::new(),
            case_sensitive: false,
            whole_word: false,
            regex: false,
            open: true,
        }
    }
}
