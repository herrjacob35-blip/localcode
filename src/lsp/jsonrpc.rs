// SPDX-License-Identifier: Apache-2.0
//! Bounded JSON-RPC 2.0 request and response encoding.

use std::collections::BTreeMap;

use crate::error::{Error, Result};
use crate::json::{parse, write, Value};

#[derive(Debug, Clone, PartialEq)]
pub enum JsonRpcMessage {
    Request {
        id: i64,
        method: String,
        params: Value,
    },
    Notification {
        method: String,
        params: Value,
    },
    Response {
        id: i64,
        result: Option<Value>,
        error: Option<Value>,
    },
}

pub fn encode_request(id: i64, method: &str, params: Value) -> Result<Vec<u8>> {
    let mut object = BTreeMap::new();
    object.insert("jsonrpc".to_owned(), Value::String("2.0".to_owned()));
    object.insert("id".to_owned(), Value::Number(id as f64));
    object.insert("method".to_owned(), Value::String(method.to_owned()));
    object.insert("params".to_owned(), params);
    Ok(write(&Value::Object(object))?.into_bytes())
}

pub fn encode_notification(method: &str, params: Value) -> Result<Vec<u8>> {
    let mut object = BTreeMap::new();
    object.insert("jsonrpc".to_owned(), Value::String("2.0".to_owned()));
    object.insert("method".to_owned(), Value::String(method.to_owned()));
    object.insert("params".to_owned(), params);
    Ok(write(&Value::Object(object))?.into_bytes())
}

pub fn decode(input: &[u8]) -> Result<JsonRpcMessage> {
    let text =
        std::str::from_utf8(input).map_err(|_| Error::new("JSON-RPC response is not UTF-8"))?;
    let value = parse(text)?;
    let Value::Object(object) = value else {
        return Err(Error::new("JSON-RPC response must be an object"));
    };
    if let Some(Value::String(method)) = object.get("method") {
        if let Some(Value::Number(id)) = object.get("id") {
            return Ok(JsonRpcMessage::Request {
                id: *id as i64,
                method: method.clone(),
                params: object.get("params").cloned().unwrap_or(Value::Null),
            });
        }
        return Ok(JsonRpcMessage::Notification {
            method: method.clone(),
            params: object.get("params").cloned().unwrap_or(Value::Null),
        });
    }
    let id = match object.get("id") {
        Some(Value::Number(id)) if id.is_finite() => *id as i64,
        _ => return Err(Error::new("JSON-RPC response id is missing")),
    };
    Ok(JsonRpcMessage::Response {
        id,
        result: object.get("result").cloned(),
        error: object.get("error").cloned(),
    })
}
