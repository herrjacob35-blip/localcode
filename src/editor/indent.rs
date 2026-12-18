// SPDX-License-Identifier: Apache-2.0
//! Tab and space indentation helpers.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndentStyle {
    Spaces(u32),
    Tab,
}

impl Default for IndentStyle {
    fn default() -> Self {
        Self::Spaces(4)
    }
}

pub fn indent_text(column: usize, style: IndentStyle) -> String {
    match style {
        IndentStyle::Tab => "\t".to_owned(),
        IndentStyle::Spaces(width) => {
            let width = width.max(1) as usize;
            " ".repeat(width.saturating_sub(column % width))
        }
    }
}
