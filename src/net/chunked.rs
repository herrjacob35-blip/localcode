// SPDX-License-Identifier: Apache-2.0
//! HTTP chunked transfer decoder.

use crate::error::{Error, Result};

pub fn decode(input: &[u8], limit: usize) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    let mut offset = 0;
    while offset < input.len() {
        let line_end = input[offset..]
            .iter()
            .position(|byte| *byte == b'\n')
            .map(|position| offset + position)
            .ok_or_else(|| Error::new("chunked transfer is missing a size line"))?;
        let mut size_line = &input[offset..line_end];
        if size_line.ends_with(b"\r") {
            size_line = &size_line[..size_line.len() - 1];
        }
        if size_line.is_empty() {
            return Err(Error::new("invalid chunk size"));
        }
        let size_text = std::str::from_utf8(size_line)
            .map_err(|_| Error::new("invalid chunk size"))?
            .split(';')
            .next()
            .unwrap_or("");
        let size = usize::from_str_radix(size_text.trim(), 16)
            .map_err(|_| Error::new("invalid chunk size"))?;
        offset = line_end + 1;
        if size == 0 {
            return Ok(output);
        }
        if size > limit || output.len().saturating_add(size) > limit {
            return Err(Error::new("chunked body exceeds the size limit"));
        }
        let chunk_end = offset
            .checked_add(size)
            .ok_or_else(|| Error::new("chunked body length overflow"))?;
        if chunk_end + 2 > input.len() {
            return Err(Error::new("chunked body is truncated"));
        }
        output.extend_from_slice(&input[offset..chunk_end]);
        if &input[chunk_end..chunk_end + 2] != b"\r\n" {
            return Err(Error::new("chunked body is missing a CRLF delimiter"));
        }
        offset = chunk_end + 2;
    }
    Err(Error::new("chunked body is truncated"))
}
