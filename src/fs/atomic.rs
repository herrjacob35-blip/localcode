// SPDX-License-Identifier: Apache-2.0
//! Atomic same-directory file replacement.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use crate::error::{Error, Result};

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    if bytes.len() > 256 * 1024 * 1024 {
        return Err(Error::new("file exceeds the atomic-write size limit"));
    }
    if path.exists() {
        let metadata = std::fs::metadata(path).map_err(|error| {
            crate::error::Error::from(error).context("could not inspect target file")
        })?;
        if metadata.permissions().readonly() {
            return Err(Error::new("the target file is read-only"));
        }
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .unwrap_or_else(|| std::ffi::OsStr::new("localcode"));
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let temp_name = format!(".{}.{}.tmp", file_name.to_string_lossy(), nonce);
    let temp = parent.join(temp_name);
    let result = (|| -> Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|error| {
                crate::error::Error::from(error).context("could not create temporary file")
            })?;
        file.write_all(bytes).map_err(|error| {
            crate::error::Error::from(error).context("could not write temporary file")
        })?;
        file.sync_all().map_err(|error| {
            crate::error::Error::from(error).context("could not fsync temporary file")
        })?;
        drop(file);
        preserve_permissions(path, &temp)?;
        std::fs::rename(&temp, path).map_err(|error| {
            crate::error::Error::from(error).context("could not replace target file")
        })?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

fn preserve_permissions(source: &Path, temp: &Path) -> Result<()> {
    if let Ok(metadata) = std::fs::metadata(source) {
        std::fs::set_permissions(temp, metadata.permissions()).map_err(|error| {
            crate::error::Error::from(error).context("could not preserve file permissions")
        })?;
    }
    Ok(())
}
