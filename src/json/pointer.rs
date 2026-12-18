// SPDX-License-Identifier: Apache-2.0
//! RFC 6901 JSON Pointer subset.

use super::value::Value;
use crate::error::{Error, Result};

pub fn resolve<'a>(value: &'a Value, pointer: &str) -> Result<&'a Value> {
    if pointer.is_empty() {
        return Ok(value);
    }
    if !pointer.starts_with('/') {
        return Err(Error::new("JSON pointer must start with '/'"));
    }
    let mut current = value;
    for part in pointer[1..].split('/') {
        let part = part.replace("~1", "/").replace("~0", "~");
        current = match current {
            Value::Object(object) => object
                .get(&part)
                .ok_or_else(|| Error::new("JSON pointer member does not exist"))?,
            Value::Array(array) => {
                if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                    return Err(Error::new("JSON pointer array index is invalid"));
                }
                let index = part
                    .parse::<usize>()
                    .map_err(|_| Error::new("JSON pointer array index is invalid"))?;
                array
                    .get(index)
                    .ok_or_else(|| Error::new("JSON pointer array index is outside the array"))?
            }
            _ => return Err(Error::new("JSON pointer cannot descend through this value")),
        };
    }
    Ok(current)
}
