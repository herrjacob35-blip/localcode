// SPDX-License-Identifier: Apache-2.0
//! Bounded HTTP and stream limits.

pub const MAX_HEADER_BYTES: usize = 64 * 1024;
pub const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_LINE_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub header_bytes: usize,
    pub body_bytes: usize,
    pub line_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            header_bytes: MAX_HEADER_BYTES,
            body_bytes: MAX_BODY_BYTES,
            line_bytes: MAX_LINE_BYTES,
        }
    }
}
