// SPDX-License-Identifier: Apache-2.0
//! Polling file-change detection.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct FileStamp {
    pub modified: Option<SystemTime>,
    pub len: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Watcher {
    stamps: std::collections::HashMap<PathBuf, FileStamp>,
}

impl Watcher {
    pub fn sample(&mut self, path: &Path) -> bool {
        let stamp = std::fs::metadata(path).ok().map(|metadata| FileStamp {
            modified: metadata.modified().ok(),
            len: metadata.len(),
        });
        let Some(stamp) = stamp else {
            self.stamps.remove(path);
            return true;
        };
        let changed = self
            .stamps
            .get(path)
            .is_none_or(|old| old.len != stamp.len || old.modified != stamp.modified);
        self.stamps.insert(path.to_path_buf(), stamp);
        changed
    }
}
