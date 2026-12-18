// SPDX-License-Identifier: Apache-2.0
//! Parsed porcelain-v1 Git status entries.

use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
    Untracked,
    Unchanged,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatusEntry {
    pub status: GitStatus,
    pub path: PathBuf,
}

pub fn parse(porcelain: &str) -> Vec<GitStatusEntry> {
    porcelain
        .split('\0')
        .filter(|entry| entry.len() >= 3)
        .filter_map(|entry| {
            let bytes = entry.as_bytes();
            let status = match (&bytes[0..2], bytes[0]) {
                ([b'?', b'?'], _) => GitStatus::Untracked,
                ([b' ', b'D'], _) => GitStatus::Deleted,
                ([b'D', _], _) => GitStatus::Deleted,
                ([b'A', _], _) => GitStatus::Added,
                ([b'R', _], _) => GitStatus::Renamed,
                ([b'M', _], _) | ([_, b'M'], _) => GitStatus::Modified,
                ([b' ', b' '], _) => GitStatus::Unchanged,
                _ => GitStatus::Unknown,
            };
            let path = entry.get(3..).unwrap_or("").trim_end().to_owned();
            if path.is_empty() {
                None
            } else {
                Some(GitStatusEntry {
                    status,
                    path: path.into(),
                })
            }
        })
        .collect()
}
