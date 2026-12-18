// SPDX-License-Identifier: Apache-2.0
//! Compact vertical and horizontal scrollbar state.

use crate::gfx::geometry::Rect;

use super::scroll::Scroll;

/// A scrollbar attached to a bounded scroll state.
#[derive(Debug, Clone, Copy)]
pub struct Scrollbar {
    pub bounds: Rect,
    pub vertical: bool,
    pub visible: bool,
}

impl Scrollbar {
    pub const fn vertical(bounds: Rect) -> Self {
        Self {
            bounds,
            vertical: true,
            visible: false,
        }
    }
    pub const fn horizontal(bounds: Rect) -> Self {
        Self {
            bounds,
            vertical: false,
            visible: false,
        }
    }
    pub fn update_visibility(&mut self, scroll: Scroll) {
        self.visible = scroll.extent > scroll.viewport;
    }
    pub fn thumb(&self, scroll: Scroll) -> Rect {
        if !self.visible || scroll.extent == 0 {
            return Rect::new(0, 0, 0, 0);
        }
        if self.vertical {
            let thumb_height = ((u64::from(scroll.viewport) * u64::from(self.bounds.height))
                / u64::from(scroll.extent))
            .max(12) as u32;
            let thumb_height = thumb_height.min(self.bounds.height);
            let travel = self.bounds.height.saturating_sub(thumb_height);
            let max = scroll.extent.saturating_sub(scroll.viewport);
            let thumb_y = if max == 0 {
                0
            } else {
                (u64::from(travel) * u64::from(scroll.offset) / u64::from(max)) as u32
            };
            Rect::new(
                self.bounds.x,
                self.bounds.y.saturating_add(thumb_y as i32),
                self.bounds.width,
                thumb_height,
            )
        } else {
            let thumb_width = ((u64::from(scroll.viewport) * u64::from(self.bounds.width))
                / u64::from(scroll.extent))
            .max(12) as u32;
            let thumb_width = thumb_width.min(self.bounds.width);
            let travel = self.bounds.width.saturating_sub(thumb_width);
            let max = scroll.extent.saturating_sub(scroll.viewport);
            let thumb_x = if max == 0 {
                0
            } else {
                (u64::from(travel) * u64::from(scroll.offset) / u64::from(max)) as u32
            };
            Rect::new(
                self.bounds.x.saturating_add(thumb_x as i32),
                self.bounds.y,
                thumb_width,
                self.bounds.height,
            )
        }
    }
}
