// SPDX-License-Identifier: Apache-2.0
//! LSP diagnostic records.

use crate::json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Information,
    Hint,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub start_line: u32,
    pub start_col: u32,
    pub end_line: u32,
    pub end_col: u32,
}

pub fn parse(params: &Value) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    let Value::Object(root) = params else {
        return diagnostics;
    };
    let Some(Value::Array(items)) = root.get("diagnostics") else {
        return diagnostics;
    };
    for item in items {
        let Value::Object(item) = item else { continue };
        let severity = match item.get("severity").and_then(|value| match value {
            Value::Number(number) => Some(*number as i64),
            _ => None,
        }) {
            Some(1) => Severity::Error,
            Some(2) => Severity::Warning,
            Some(3) => Severity::Information,
            _ => Severity::Hint,
        };
        let message = item
            .get("message")
            .and_then(|value| match value {
                Value::String(text) => Some(text.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let range = item.get("range").and_then(|value| match value {
            Value::Object(range) => Some(range),
            _ => None,
        });
        let (start_line, start_col, end_line, end_col) = range
            .map(|range| {
                let start = range.get("start").and_then(position).unwrap_or((0, 0));
                let end = range.get("end").and_then(position).unwrap_or(start);
                (start.0, start.1, end.0, end.1)
            })
            .unwrap_or((0, 0, 0, 0));
        diagnostics.push(Diagnostic {
            severity,
            message,
            start_line,
            start_col,
            end_line,
            end_col,
        });
    }
    diagnostics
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
