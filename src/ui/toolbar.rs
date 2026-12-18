// SPDX-License-Identifier: Apache-2.0
//! Horizontal toolbar of command identifiers.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone, Default)]
pub struct Toolbar {
    pub commands: Vec<String>,
    pub bounds: Rect,
}

impl Toolbar {
    pub fn new(commands: Vec<String>, bounds: Rect) -> Self {
        Self { commands, bounds }
    }
}
