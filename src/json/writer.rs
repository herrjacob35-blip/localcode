// SPDX-License-Identifier: Apache-2.0
//! Dependency-free JSON serialization.

use super::value::Value;
use crate::error::{Error, Result};

pub fn write(value: &Value) -> Result<String> {
    let mut output = String::new();
    write_value(value, &mut output, 0)?;
    Ok(output)
}

fn write_value(value: &Value, output: &mut String, depth: usize) -> Result<()> {
    if depth > 64 {
        return Err(Error::new("JSON nesting exceeds the depth limit"));
    }
    match value {
        Value::Null => output.push_str("null"),
        Value::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
        Value::Number(number) => {
            if !number.is_finite() {
                return Err(Error::new("cannot write a non-finite JSON number"));
            }
            output.push_str(&number.to_string());
        }
        Value::String(text) => write_string(text, output),
        Value::Array(values) => {
            output.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_value(value, output, depth + 1)?;
            }
            output.push(']');
        }
        Value::Object(object) => {
            output.push('{');
            for (index, (key, value)) in object.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_string(key, output);
                output.push(':');
                write_value(value, output, depth + 1)?;
            }
            output.push('}');
        }
    }
    Ok(())
}

fn write_string(text: &str, output: &mut String) {
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{001f}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
}
