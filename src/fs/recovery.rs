// SPDX-License-Identifier: Apache-2.0
//! Crash recovery snapshots in a state directory.

use std::path::{Path, PathBuf};

use crate::error::Result;

use super::atomic;

pub fn snapshot_path(state_dir: &Path, key: &str) -> PathBuf {
    let safe_key: String = key
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .take(128)
        .collect();
    state_dir
        .join("recovery")
        .join(format!("{safe_key}.snapshot"))
}

pub fn write_snapshot(state_dir: &Path, key: &str, text: &str) -> Result<PathBuf> {
    let directory = state_dir.join("recovery");
    std::fs::create_dir_all(&directory)?;
    let path = snapshot_path(state_dir, key);
    atomic::atomic_write(&path, text.as_bytes())?;
    Ok(path)
}

pub fn read_snapshot(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            Err(crate::error::Error::from(error).context("could not read recovery snapshot"))
        }
    }
}
