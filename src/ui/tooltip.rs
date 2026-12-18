// SPDX-License-Identifier: Apache-2.0
//! Delayed tooltip text and position.

use crate::gfx::geometry::Rect;

use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Tooltip {
    pub text: String,
    pub bounds: Rect,
    pub delay: Duration,
    pub visible: bool,
}

impl Tooltip {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            bounds: Rect::default(),
            delay: Duration::from_millis(500),
            visible: false,
        }
    }
    pub fn show_at(&mut self, x: i32, y: i32) {
        self.bounds = Rect::new(
            x,
            y,
            (self.text.len().saturating_mul(8).min(480)) as u32,
            24,
        );
        self.visible = true;
    }
}
