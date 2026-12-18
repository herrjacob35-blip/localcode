// SPDX-License-Identifier: Apache-2.0
//! In-app open/save-file dialog state.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone)]
pub struct FileDialog {
    pub title: String,
    pub directory: String,
    pub filename: String,
    pub bounds: Rect,
    pub open: bool,
    pub save_mode: bool,
}

impl FileDialog {
    pub fn open_file(directory: impl Into<String>, bounds: Rect) -> Self {
        Self {
            title: "Open File".to_owned(),
            directory: directory.into(),
            filename: String::new(),
            bounds,
            open: true,
            save_mode: false,
        }
    }
    pub fn save_file(directory: impl Into<String>, bounds: Rect) -> Self {
        Self {
            title: "Save File".to_owned(),
            directory: directory.into(),
            filename: String::new(),
            bounds,
            open: true,
            save_mode: true,
        }
    }
    pub fn close(&mut self) {
        self.open = false;
    }
}
