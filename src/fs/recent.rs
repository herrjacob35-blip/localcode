// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Apache-2.0
//! Bounded recent-project list.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Recent {
    pub paths: Vec<PathBuf>,
    limit: usize,
}

impl Recent {
    pub fn new(limit: usize) -> Self {
        Self {
            paths: Vec::new(),
            limit: limit.min(50),
        }
    }
    pub fn add(&mut self, path: impl AsRef<Path>) {
        let path = path.as_ref();
        self.paths.retain(|existing| existing != path);
        self.paths.insert(0, path.to_path_buf());
        self.paths.truncate(self.limit);
    }
}
