// SPDX-License-Identifier: Apache-2.0
//! Large-file degraded-mode thresholds.

pub const DEFAULT_LARGE_FILE_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LargeFileMode {
    pub threshold: u64,
}

impl LargeFileMode {
    pub const fn default_threshold() -> Self {
        Self {
            threshold: DEFAULT_LARGE_FILE_BYTES,
        }
    }
    pub const fn enabled(&self, size: u64) -> bool {
        size >= self.threshold
    }
}
