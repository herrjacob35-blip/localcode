// SPDX-License-Identifier: Apache-2.0
//! Replacement range application.

use super::buffer::Buffer;
use super::search::{find_all, SearchOptions};
use crate::error::Result;

pub fn replace_all(
    buffer: &mut Buffer,
    needle: &str,
    replacement: &str,
    options: SearchOptions,
) -> Result<usize> {
    if needle.is_empty() {
        return Ok(0);
    }
    let matches = find_all(buffer.text(), needle, options);
    let mut count = 0;
    for (start, end) in matches.into_iter().rev() {
        buffer.replace(start, end, replacement)?;
        count += 1;
    }
    Ok(count)
}
