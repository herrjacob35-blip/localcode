// SPDX-License-Identifier: Apache-2.0
//! Horizontal application menu bar.

use crate::gfx::geometry::Rect;

use super::menu::Menu;

#[derive(Debug, Clone, Default)]
pub struct Menubar {
    pub menus: Vec<(String, Menu)>,
    pub selected: Option<usize>,
    pub bounds: Rect,
}

impl Menubar {
    pub fn new(menus: Vec<(String, Menu)>, bounds: Rect) -> Self {
        let selected = if menus.is_empty() { None } else { Some(0) };
        Self {
            menus,
            selected,
            bounds,
        }
    }
}
