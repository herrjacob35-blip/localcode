// SPDX-License-Identifier: Apache-2.0
//! NDJSON and Server-Sent Events parsing.

use crate::error::{Error, Result};
use crate::json::{parse, Value};

pub fn parse_ndjson(text: &str, line_limit: usize) -> Result<Vec<Value>> {
    let mut values = Vec::new();
    for line in text.lines() {
        if line.len() > line_limit {
            return Err(Error::new("NDJSON line exceeds the size limit"));
        }
        if line.trim().is_empty() {
            continue;
        }
        values.push(parse(line)?);
        if values.len() >= 100_000 {
            return Err(Error::new("NDJSON response exceeds the event limit"));
        }
    }
    Ok(values)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
}

pub fn parse_sse(text: &str, line_limit: usize) -> Result<Vec<SseEvent>> {
    let mut events = Vec::new();
    let mut event_type = None;
    let mut data = Vec::new();
    for line in text.lines() {
        if line.len() > line_limit {
            return Err(Error::new("SSE line exceeds the size limit"));
        }
        if line.is_empty() {
            if !data.is_empty() {
                events.push(SseEvent {
                    event: event_type.take(),
                    data: data.join("\n"),
                });
                data.clear();
            }
            continue;
        }
        if line.starts_with(':') {
            continue;
        }
        let (field, value) = line.split_once(':').map_or((line, ""), |(field, value)| {
            (field, value.strip_prefix(' ').unwrap_or(value))
        });
        match field {
            "event" => event_type = Some(value.to_owned()),
            "data" => data.push(value.to_owned()),
            _ => {}
        }
    }
    if !data.is_empty() {
        events.push(SseEvent {
            event: event_type,
            data: data.join("\n"),
        });
    }
    Ok(events)
}
