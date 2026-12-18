// SPDX-License-Identifier: Apache-2.0
//! Open project root and top-level file metadata.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub root: PathBuf,
}

impl Project {
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref();
        if !root.is_dir() {
            return Err(Error::new("the project path is not a directory"));
        }
        let root = std::fs::canonicalize(root)
            .map_err(|error| crate::error::Error::from(error).context("could not open project"))?;
        Ok(Self { root })
    }
    pub fn contains(&self, path: &Path) -> bool {
        super::path_safe::inside(&self.root, path)
    }
}
