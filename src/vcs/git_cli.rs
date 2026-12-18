// SPDX-License-Identifier: Apache-2.0
//! Fixed-argument read-only Git subprocess wrapper.

use std::path::Path;
use std::process::Command;

use crate::error::{Error, Result};

pub fn status(root: &Path) -> Result<String> {
    if !root.is_dir() {
        return Err(Error::new("Git repository root is not a directory"));
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("status")
        .arg("--porcelain=v1")
        .arg("-z")
        .output()
        .map_err(|error| crate::error::Error::from(error).context("could not run git"))?;
    if !output.status.success() {
        return Err(Error::new("git status failed"));
    }
    String::from_utf8(output.stdout).map_err(|_| Error::new("git status returned invalid UTF-8"))
}

pub fn diff_unified(root: &Path, path: &Path) -> Result<String> {
    if !root.is_dir() {
        return Err(Error::new("Git repository root is not a directory"));
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .arg("diff")
        .arg("--")
        .arg(path)
        .output()
        .map_err(|error| crate::error::Error::from(error).context("could not run git diff"))?;
    if !output.status.success() {
        return Err(Error::new("git diff failed"));
    }
    String::from_utf8(output.stdout).map_err(|_| Error::new("git diff returned invalid UTF-8"))
}
