// SPDX-License-Identifier: Apache-2.0
//! UTF-8 text buffer with bounded storage.

use crate::error::{Error, Result};

pub const MAX_BUFFER_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Buffer {
    text: String,
}

impl Buffer {
    pub fn new(text: impl Into<String>) -> Result<Self> {
        let text = text.into();
        if text.len() > MAX_BUFFER_BYTES {
            return Err(Error::new("buffer exceeds the 256 MiB size limit"));
        }
        Ok(Self { text })
    }
    pub fn len(&self) -> usize {
        self.text.len()
    }
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }
    pub fn clamp_offset(&self, offset: usize) -> usize {
        let mut offset = offset.min(self.text.len());
        while !self.text.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }
    pub fn insert(&mut self, offset: usize, text: &str) -> Result<usize> {
        let offset = self.clamp_offset(offset);
        let new_len = self
            .text
            .len()
            .checked_add(text.len())
            .ok_or_else(|| Error::new("buffer length overflow"))?;
        if new_len > MAX_BUFFER_BYTES {
            return Err(Error::new("buffer exceeds the 256 MiB size limit"));
        }
        self.text.insert_str(offset, text);
        Ok(offset + text.len())
    }
    pub fn delete(&mut self, start: usize, end: usize) -> Result<String> {
        let start = self.clamp_offset(start);
        let end = self.clamp_offset(end.max(start));
        if start == end {
            return Ok(String::new());
        }
        let removed = self.text[start..end].to_owned();
        self.text.replace_range(start..end, "");
        Ok(removed)
    }
    pub fn replace(&mut self, start: usize, end: usize, text: &str) -> Result<(String, usize)> {
        let removed = self.delete(start, end)?;
        let end = self.insert(start, text)?;
        Ok((removed, end))
    }
    pub fn line_at(&self, line: usize) -> Option<&str> {
        self.text.split('\n').nth(line)
    }
    pub fn lines(&self) -> impl Iterator<Item = &str> {
        self.text.split('\n')
    }
}
