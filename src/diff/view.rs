// SPDX-License-Identifier: Apache-2.0
//! Unified and side-by-side diff view state.

use super::myers::{diff_lines, DiffLine};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLayout {
    Unified,
    SideBySide,
}

#[derive(Debug, Clone)]
pub struct DiffView {
    pub layout: DiffLayout,
    pub lines: Vec<DiffLine>,
}

impl DiffView {
    pub fn new(old: &str, new: &str, layout: DiffLayout) -> crate::error::Result<Self> {
        Ok(Self {
            layout,
            lines: diff_lines(old, new)?,
        })
    }
}
