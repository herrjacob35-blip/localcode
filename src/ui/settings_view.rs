// SPDX-License-Identifier: Apache-2.0
//! Settings page state.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone)]
pub struct SettingsView {
    pub bounds: Rect,
    pub selected_section: usize,
    pub sections: Vec<String>,
}

impl SettingsView {
    pub fn new(sections: Vec<String>, bounds: Rect) -> Self {
        Self {
            bounds,
            selected_section: 0,
            sections,
        }
    }
}
