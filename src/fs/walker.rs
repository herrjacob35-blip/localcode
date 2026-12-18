// SPDX-License-Identifier: Apache-2.0
//! Iterative, symlink-safe directory walker.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

pub const MAX_ENTRIES: usize = 100_000;
pub const MAX_DEPTH: usize = 64;

pub fn walk(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.is_dir() {
        return Err(Error::new("project directory does not exist"));
    }
    let mut entries = Vec::new();
    let mut pending = vec![(root.to_path_buf(), 0usize)];
    while let Some((directory, depth)) = pending.pop() {
        if depth >= MAX_DEPTH {
            return Err(Error::new("directory tree exceeds the depth limit"));
        }
        let read = std::fs::read_dir(&directory).map_err(|error| {
            crate::error::Error::from(error).context("could not read project directory")
        })?;
        for item in read {
            let item = item.map_err(crate::error::Error::from)?;
            if entries.len() >= MAX_ENTRIES {
                return Err(Error::new("project tree exceeds the entry limit"));
            }
            let path = item.path();
            let file_type = item.file_type().map_err(crate::error::Error::from)?;
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                pending.push((path.clone(), depth + 1));
            }
            entries.push(path);
        }
    }
    entries.sort();
    Ok(entries)
}
