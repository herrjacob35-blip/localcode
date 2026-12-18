// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Apache-2.0
//! Visible-line editor viewport.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct View {
    pub first_line: usize,
    pub visible_lines: usize,
    pub scroll_x: u32,
}

impl View {
    pub const fn new(visible_lines: usize) -> Self {
        Self {
            first_line: 0,
            visible_lines,
            scroll_x: 0,
        }
    }
    pub fn set_first_line(&mut self, first: usize, line_count: usize) {
        self.first_line = first.min(line_count.saturating_sub(1));
    }
    pub fn visible_range(&self, line_count: usize) -> (usize, usize) {
        let start = self.first_line.min(line_count);
        (
            start,
            start.saturating_add(self.visible_lines).min(line_count),
        )
    }
}
