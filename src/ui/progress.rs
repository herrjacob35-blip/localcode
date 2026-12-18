// SPDX-License-Identifier: Apache-2.0
//! Determinate and indeterminate progress state.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone, Copy)]
pub struct Progress {
    pub bounds: Rect,
    pub value: u32,
    pub maximum: u32,
    pub indeterminate: bool,
}

impl Progress {
    pub const fn determinate(bounds: Rect, maximum: u32) -> Self {
        Self {
            bounds,
            value: 0,
            maximum,
            indeterminate: false,
        }
    }
    pub fn set(&mut self, value: u32) {
        self.value = value.min(self.maximum);
    }
    pub fn fraction(&self) -> f32 {
        if self.indeterminate || self.maximum == 0 {
            0.0
        } else {
            self.value as f32 / self.maximum as f32
        }
    }
}
