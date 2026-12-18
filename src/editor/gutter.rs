// SPDX-License-Identifier: Apache-2.0
//! Line-number gutter layout.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gutter {
    pub width: u32,
    pub show_line_numbers: bool,
}

impl Default for Gutter {
    fn default() -> Self {
        Self {
            width: 56,
            show_line_numbers: true,
        }
    }
}

pub fn line_number_width(line_count: usize) -> u32 {
    let digits = line_count.max(1).to_string().len().max(2) as u32;
    digits.saturating_mul(10).saturating_add(16)
}
