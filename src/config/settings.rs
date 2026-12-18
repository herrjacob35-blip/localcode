// SPDX-License-Identifier: Apache-2.0
//! Runtime settings with safe-mode defaults.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    pub safe_mode: bool,
    pub lsp_enabled: bool,
    pub ai_enabled: bool,
    pub allow_non_loopback: bool,
    pub inline_completion: bool,
    pub large_file_bytes: u64,
}

impl Settings {
    pub fn safe() -> Self {
        Self {
            safe_mode: true,
            lsp_enabled: false,
            ai_enabled: false,
            allow_non_loopback: false,
            inline_completion: false,
            large_file_bytes: 20 * 1024 * 1024,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            safe_mode: false,
            lsp_enabled: false,
            ai_enabled: true,
            allow_non_loopback: false,
            inline_completion: false,
            large_file_bytes: 20 * 1024 * 1024,
        }
    }
}
