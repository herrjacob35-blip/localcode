// SPDX-License-Identifier: Apache-2.0
//! Fuzzy command palette state.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone)]
pub struct CommandPalette {
    pub bounds: Rect,
    pub query: String,
    pub commands: Vec<String>,
    pub matches: Vec<usize>,
    pub open: bool,
}

impl CommandPalette {
    pub fn new(commands: Vec<String>, bounds: Rect) -> Self {
        Self {
            bounds,
            query: String::new(),
            commands,
            matches: Vec::new(),
            open: false,
        }
    }
    pub fn update(&mut self) {
        let query = self.query.to_ascii_lowercase();
        self.matches = self
            .commands
            .iter()
            .enumerate()
            .filter_map(|(index, command)| {
                command
                    .to_ascii_lowercase()
                    .contains(&query)
                    .then_some(index)
            })
            .take(100)
            .collect();
    }
    pub fn open(&mut self) {
        self.open = true;
        self.update();
    }
    pub fn close(&mut self) {
        self.open = false;
    }
}
