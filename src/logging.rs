// SPDX-License-Identifier: Apache-2.0
//! Small file logger for startup diagnostics; it never sends data over a network.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::error::{Error, Result};

const MAX_LOG_BYTES: u64 = 1_048_576;
static LOG_FILE: OnceLock<Mutex<File>> = OnceLock::new();

/// Opens the state-directory log file and rotates an oversized previous log.
pub fn init(state_dir: &Path) -> Result<()> {
    fs::create_dir_all(state_dir).map_err(|error| {
        Error::from(error).context("could not create the localcode state directory")
    })?;
    let path = state_dir.join("localcode.log");
    rotate_if_needed(&path)?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| Error::from(error).context("could not open the local log"))?;
    LOG_FILE
        .set(Mutex::new(file))
        .map_err(|_| Error::new("logging was already initialized"))
}

/// Writes a diagnostic message when logging has been initialized.
pub fn log(level: &str, message: &str) -> Result<()> {
    let file = LOG_FILE
        .get()
        .ok_or_else(|| Error::new("logging has not been initialized"))?;
    let mut file = file
        .lock()
        .map_err(|_| Error::new("the local log is unavailable"))?;
    writeln!(file, "[{level}] {message}")
        .map_err(|error| Error::from(error).context("could not write to the local log"))
}

fn rotate_if_needed(path: &Path) -> Result<()> {
    let size = match fs::metadata(path) {
        Ok(metadata) => metadata.len(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(Error::from(error).context("could not inspect the local log")),
    };
    if size > MAX_LOG_BYTES {
        let rotated = rotated_path(path);
        match fs::remove_file(&rotated) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(Error::from(error).context("could not rotate the local log")),
        }
        fs::rename(path, rotated)
            .map_err(|error| Error::from(error).context("could not rotate the local log"))?;
    }
    Ok(())
}

fn rotated_path(path: &Path) -> PathBuf {
    let mut rotated = path.as_os_str().to_owned();
    rotated.push(".1");
    PathBuf::from(rotated)
}

#[cfg(test)]
mod tests {
    use super::rotated_path;
    use std::path::Path;

    #[test]
    fn rotated_file_uses_a_sibling_name() {
        assert_eq!(
            rotated_path(Path::new("/state/localcode.log")),
            Path::new("/state/localcode.log.1")
        );
    }
}
