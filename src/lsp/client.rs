// SPDX-License-Identifier: Apache-2.0
//! Minimal gated LSP client lifecycle and feature requests.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{Error, Result};
use crate::json::Value;

use super::capabilities::Capabilities;
use super::jsonrpc::{decode, encode_notification, encode_request, JsonRpcMessage};
use super::transport::LspTransport;

pub struct LspClient {
    enabled: bool,
    transport: Option<LspTransport>,
    next_id: i64,
    pub capabilities: Capabilities,
}

impl LspClient {
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            transport: None,
            next_id: 1,
            capabilities: Capabilities::default(),
        }
    }

    pub fn start(enabled: bool, server: &str, args: &[String], root: &Path) -> Result<Self> {
        if !enabled {
            return Ok(Self::disabled());
        }
        let transport = LspTransport::spawn(server, args, root)?;
        let mut client = Self {
            enabled: true,
            transport: Some(transport),
            next_id: 1,
            capabilities: Capabilities::default(),
        };
        client.initialize(root)?;
        Ok(client)
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    fn initialize(&mut self, root: &Path) -> Result<()> {
        let root_uri = format!("file://{}", root.to_string_lossy().replace('\\', "/"));
        let mut capabilities = BTreeMap::new();
        capabilities.insert("hover".to_owned(), Value::Object(BTreeMap::new()));
        capabilities.insert("definition".to_owned(), Value::Object(BTreeMap::new()));
        capabilities.insert(
            "completion".to_owned(),
            Value::Object(BTreeMap::from([(
                "completionItem".to_owned(),
                Value::Object(BTreeMap::new()),
            )])),
        );
        let mut params = BTreeMap::new();
        params.insert("processId".to_owned(), Value::Null);
        params.insert("rootUri".to_owned(), Value::String(root_uri));
        params.insert("capabilities".to_owned(), Value::Object(capabilities));
        let id = self.next_id();
        let body = encode_request(id, "initialize", Value::Object(params))?;
        let transport = self
            .transport
            .as_mut()
            .ok_or_else(|| Error::new("LSP transport is unavailable"))?;
        transport.send(&body)?;
        loop {
            let response = decode(&transport.receive()?)?;
            match response {
                JsonRpcMessage::Response {
                    id: response_id,
                    result,
                    error,
                } if response_id == id => {
                    if let Some(error) = error {
                        return Err(Error::new(format!("LSP initialize failed: {error:?}")));
                    }
                    if let Some(result) = result {
                        self.capabilities = Capabilities::from_initialize_result(&result);
                    }
                    break;
                }
                JsonRpcMessage::Notification { .. }
                | JsonRpcMessage::Request { .. }
                | JsonRpcMessage::Response { .. } => {}
            }
        }
        let initialized = encode_notification("initialized", Value::Object(BTreeMap::new()))?;
        let transport = self
            .transport
            .as_mut()
            .ok_or_else(|| Error::new("LSP transport is unavailable"))?;
        transport.send(&initialized)?;
        Ok(())
    }

    fn next_id(&mut self) -> i64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    pub fn request_feature(&mut self, method: &str, params: Value) -> Result<Value> {
        if !self.enabled {
            return Err(Error::new("LSP is disabled"));
        }
        let id = self.next_id();
        let body = encode_request(id, method, params)?;
        let transport = self
            .transport
            .as_mut()
            .ok_or_else(|| Error::new("LSP transport is unavailable"))?;
        transport.send(&body)?;
        loop {
            let response = decode(&transport.receive()?)?;
            match response {
                JsonRpcMessage::Response {
                    id: response_id,
                    result,
                    error,
                } if response_id == id => {
                    if let Some(error) = error {
                        return Err(Error::new(format!("LSP request failed: {error:?}")));
                    }
                    return Ok(result.unwrap_or(Value::Null));
                }
                JsonRpcMessage::Notification { .. }
                | JsonRpcMessage::Request { .. }
                | JsonRpcMessage::Response { .. } => {}
            }
        }
    }

    pub fn hover(&mut self, uri: &str, line: u32, character: u32) -> Result<Value> {
        self.request_feature(
            "textDocument/hover",
            text_document_position(uri, line, character),
        )
    }

    pub fn definition(&mut self, uri: &str, line: u32, character: u32) -> Result<Value> {
        self.request_feature(
            "textDocument/definition",
            text_document_position(uri, line, character),
        )
    }

    pub fn completion(&mut self, uri: &str, line: u32, character: u32) -> Result<Value> {
        self.request_feature(
            "textDocument/completion",
            text_document_position(uri, line, character),
        )
    }

    pub fn receive_notification(&mut self) -> Result<Option<(String, Value)>> {
        if !self.enabled {
            return Ok(None);
        }
        let transport = self
            .transport
            .as_mut()
            .ok_or_else(|| Error::new("LSP transport is unavailable"))?;
        match decode(&transport.receive()?)? {
            JsonRpcMessage::Notification { method, params } => Ok(Some((method, params))),
            _ => Ok(None),
        }
    }
}

fn text_document_position(uri: &str, line: u32, character: u32) -> Value {
    let mut text_document = BTreeMap::new();
    text_document.insert("uri".to_owned(), Value::String(uri.to_owned()));
    let mut position = BTreeMap::new();
    position.insert("line".to_owned(), Value::Number(line as f64));
    position.insert("character".to_owned(), Value::Number(character as f64));
    let mut params = BTreeMap::new();
    params.insert("textDocument".to_owned(), Value::Object(text_document));
    params.insert("position".to_owned(), Value::Object(position));
    Value::Object(params)
}
