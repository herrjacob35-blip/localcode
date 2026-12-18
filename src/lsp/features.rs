// SPDX-License-Identifier: Apache-2.0
//! Hover, definition, and completion result types.

use crate::json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    pub uri: String,
    pub line: u32,
    pub character: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: String,
    pub detail: Option<String>,
}

pub fn locations(result: &Value) -> Vec<Location> {
    let mut locations = Vec::new();
    let items = match result {
        Value::Array(items) => items.as_slice(),
        Value::Object(location) => {
            if let Some(uri) = location.get("uri").and_then(string) {
                if let Some(range) = location.get("range").and_then(object) {
                    if let Some(start) = range.get("start").and_then(position) {
                        locations.push(Location {
                            uri,
                            line: start.0,
                            character: start.1,
                        });
                    }
                }
            }
            return locations;
        }
        _ => return locations,
    };
    for item in items {
        if let Value::Object(location) = item {
            if let (Some(uri), Some(range)) = (
                location.get("uri").and_then(string),
                location.get("range").and_then(object),
            ) {
                if let Some(start) = range.get("start").and_then(position) {
                    locations.push(Location {
                        uri,
                        line: start.0,
                        character: start.1,
                    });
                }
            }
        }
    }
    locations
}

pub fn completions(result: &Value) -> Vec<CompletionItem> {
    let items = match result {
        Value::Object(result) => match result.get("items") {
            Some(Value::Array(items)) => items,
            _ => return Vec::new(),
        },
        Value::Array(items) => items,
        _ => return Vec::new(),
    };
    items
        .iter()
        .filter_map(|item| {
            let Value::Object(item) = item else {
                return None;
            };
            let label = item.get("label").and_then(string)?;
            let detail = item.get("detail").and_then(string);
            Some(CompletionItem { label, detail })
        })
        .collect()
}

fn object(value: &Value) -> Option<&std::collections::BTreeMap<String, Value>> {
    match value {
        Value::Object(object) => Some(object),
        _ => None,
    }
}
fn string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        _ => None,
    }
}
fn position(value: &Value) -> Option<(u32, u32)> {
    let Value::Object(position) = value else {
        return None;
    };
    let line = position.get("line").and_then(|value| match value {
        Value::Number(number) => Some(*number as u32),
        _ => None,
    })?;
    let character = position.get("character").and_then(|value| match value {
        Value::Number(number) => Some(*number as u32),
        _ => None,
    })?;
    Some((line, character))
}
