// SPDX-License-Identifier: Apache-2.0
//! Project-root jail and normalized path checks.

use std::path::{Component, Path, PathBuf};

use crate::error::{Error, Result};

pub fn normalize(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => result.push(prefix.as_os_str()),
            Component::RootDir => result.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            Component::Normal(part) => result.push(part),
        }
    }
    result
}

pub fn inside(root: &Path, candidate: &Path) -> bool {
    normalize(candidate).starts_with(normalize(root))
}

pub fn project_path(root: &Path, candidate: &Path) -> Result<PathBuf> {
    let normalized = normalize(candidate);
    if normalized.is_absolute() {
        if !inside(root, &normalized) {
            return Err(Error::new("path escapes the project root"));
        }
        Ok(normalized)
    } else {
        Ok(normalize(&root.join(normalized)))
    }
}
