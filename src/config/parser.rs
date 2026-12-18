// SPDX-License-Identifier: Apache-2.0
//! Bounded key=value configuration parser.

use std::collections::BTreeMap;

use crate::error::{Error, Result};

pub const MAX_CONFIG_BYTES: usize = 256 * 1024;

pub fn parse(text: &str) -> Result<BTreeMap<String, String>> {
    if text.len() > MAX_CONFIG_BYTES {
        return Err(Error::new("configuration exceeds the size limit"));
    }
    let mut values = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| Error::new("configuration line must use key=value"))?;
        let key = key.trim();
        if key.is_empty() || key.len() > 128 {
            return Err(Error::new("configuration key is invalid"));
        }
        let value = value.trim();
        if value.len() > 4096 {
            return Err(Error::new("configuration value is too large"));
        }
        values.insert(key.to_owned(), value.to_owned());
    }
    Ok(values)
}
