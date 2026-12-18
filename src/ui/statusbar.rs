// SPDX-License-Identifier: Apache-2.0
//! Bottom status area.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone, Default)]
pub struct Statusbar {
    pub left: String,
    pub right: String,
    pub bounds: Rect,
}

impl Statusbar {
    pub fn new(left: impl Into<String>, right: impl Into<String>, bounds: Rect) -> Self {
        Self {
            left: left.into(),
            right: right.into(),
            bounds,
        }
    }
}
