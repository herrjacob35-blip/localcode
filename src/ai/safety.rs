// SPDX-License-Identifier: Apache-2.0
//! Prompt delimiting and AI safety invariants.

pub const CONTEXT_START: &str = "<localcode-untrusted-file-content>";
pub const CONTEXT_END: &str = "</localcode-untrusted-file-content>";

pub fn delimit(text: &str) -> String {
    format!("{CONTEXT_START}\n{text}\n{CONTEXT_END}")
}

pub fn is_safe_output(text: &str) -> bool {
    text.len() <= 16 * 1024 * 1024 && !text.contains('\0')
}
