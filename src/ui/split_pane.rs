// SPDX-License-Identifier: Apache-2.0
//! Resizable two-region split layout.

use crate::gfx::geometry::Rect;

use super::layout::{self, Axis};

#[derive(Debug, Clone, Copy)]
pub struct SplitPane {
    pub bounds: Rect,
    pub axis: Axis,
    pub split: u32,
}

impl SplitPane {
    pub const fn new(bounds: Rect, axis: Axis, split: u32) -> Self {
        Self {
            bounds,
            axis,
            split,
        }
    }
    pub fn set_split(&mut self, split: u32) {
        let maximum = match self.axis {
            Axis::Horizontal => self.bounds.width,
            Axis::Vertical => self.bounds.height,
        };
        self.split = split.min(maximum);
    }
    pub fn regions(&self) -> (Rect, Rect) {
        layout::split(self.bounds, self.axis, self.split)
    }
}
