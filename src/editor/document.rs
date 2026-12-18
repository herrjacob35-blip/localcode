// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Apache-2.0
//! Buffer plus path and dirty state.

use std::path::PathBuf;

use super::buffer::Buffer;

#[derive(Debug, Clone)]
pub struct Document {
    pub buffer: Buffer,
    pub path: Option<PathBuf>,
    pub dirty: bool,
}

impl Document {
    pub fn new(buffer: Buffer) -> Self {
        Self {
            buffer,
            path: None,
            dirty: false,
        }
    }
    pub fn open(path: PathBuf, buffer: Buffer) -> Self {
        Self {
            buffer,
            path: Some(path),
            dirty: false,
        }
    }
    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}
