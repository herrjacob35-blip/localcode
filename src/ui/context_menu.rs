// SPDX-License-Identifier: Apache-2.0
//! Point-positioned context menu.

use crate::gfx::geometry::Rect;

use super::menu::Menu;

#[derive(Debug, Clone, Default)]
pub struct ContextMenu {
    pub menu: Menu,
    pub bounds: Rect,
    pub open: bool,
}

impl ContextMenu {
    pub fn open_at(&mut self, x: i32, y: i32) {
        self.bounds = Rect::new(
            x,
            y,
            220,
            self.menu.items.len().saturating_mul(24).min(480) as u32,
        );
        self.open = true;
    }
    pub fn close(&mut self) {
        self.open = false;
    }
}
