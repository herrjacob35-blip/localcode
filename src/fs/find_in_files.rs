// SPDX-License-Identifier: Apache-2.0
//! Bounded text search across a project tree.

use std::path::{Path, PathBuf};

use crate::error::Result;

use super::ignore::IgnoreRules;
use super::walker;

pub const MAX_MATCHES: usize = 10_000;
pub const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    pub path: PathBuf,
    pub line: usize,
    pub text: String,
}

pub fn find(root: &Path, needle: &str, ignore: &IgnoreRules) -> Result<Vec<Match>> {
    let mut matches = Vec::new();
    if needle.is_empty() {
        return Ok(matches);
    }
    for path in walker::walk(root)? {
        if matches.len() >= MAX_MATCHES {
            break;
        }
        if let Ok(relative) = path.strip_prefix(root) {
            if ignore.ignored(relative.to_string_lossy().replace('\\', "/").as_ref()) {
                continue;
            }
        }
        let metadata = std::fs::metadata(&path).map_err(crate::error::Error::from)?;
        if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES {
            continue;
        }
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => continue,
        };
        for (line, content) in text.lines().enumerate() {
            if content.contains(needle) {
                matches.push(Match {
                    path: path.clone(),
                    line: line + 1,
                    text: content.to_owned(),
                });
                if matches.len() >= MAX_MATCHES {
                    break;
                }
            }
        }
    }
    Ok(matches)
}
