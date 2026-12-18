// SPDX-License-Identifier: Apache-2.0
//! Ollama local HTTP backend.

use std::collections::BTreeMap;

use crate::error::Result;
use crate::json::{parse, write, Value};
use crate::net::{HttpClient, HttpRequest, Url};

use super::backend::LocalBackend;
use super::cancel::CancelToken;
use super::models::ModelInfo;

#[derive(Debug, Clone)]
pub struct Ollama {
    pub base_url: Url,
    pub client: HttpClient,
}

impl Ollama {
    pub fn new(host: &str, port: u16) -> crate::error::Result<Self> {
        Ok(Self {
            base_url: Url::parse(&format!("http://{host}:{port}"))?,
            client: HttpClient::default(),
        })
    }
}

impl LocalBackend for Ollama {
    fn name(&self) -> &str {
        "Ollama"
    }
    fn health(&mut self) -> Result<bool> {
        let mut url = self.base_url.clone();
        url.path = "/api/tags".to_owned();
        Ok(self.client.request(&url, &HttpRequest::get()).is_ok())
    }
    fn list_models(&mut self) -> Result<Vec<ModelInfo>> {
        let mut url = self.base_url.clone();
        url.path = "/api/tags".to_owned();
        let response = self.client.request(&url, &HttpRequest::get())?;
        let text = String::from_utf8_lossy(&response.body);
        let value = parse(&text)?;
        let mut models = Vec::new();
        if let Value::Object(root) = value {
            if let Some(Value::Array(entries)) = root.get("models") {
                for entry in entries {
                    if let Value::Object(entry) = entry {
                        if let Some(Value::String(name)) =
                            entry.get("name").or_else(|| entry.get("model"))
                        {
                            models.push(ModelInfo {
                                id: name.clone(),
                                name: name.clone(),
                                streaming: true,
                            });
                        }
                    }
                }
            }
        }
        Ok(models)
    }
    fn chat(
        &mut self,
        model: &str,
        prompt: &str,
        cancel: &CancelToken,
        on_chunk: &mut dyn FnMut(&str),
    ) -> Result<String> {
        if cancel.is_cancelled() {
            return Ok(String::new());
        }
        let mut message = BTreeMap::new();
        message.insert(
            "role".to_owned(),
            super_json::Value::String("user".to_owned()),
        );
        message.insert(
            "content".to_owned(),
            super_json::Value::String(prompt.to_owned()),
        );
        let mut body = BTreeMap::new();
        body.insert(
            "model".to_owned(),
            super_json::Value::String(model.to_owned()),
        );
        body.insert(
            "messages".to_owned(),
            super_json::Value::Array(vec![super_json::Value::Object(message)]),
        );
        body.insert("stream".to_owned(), super_json::Value::Bool(false));
        let body = write(&super_json::Value::Object(body))?;
        let mut url = self.base_url.clone();
        url.path = "/api/chat".to_owned();
        let response = self
            .client
            .request(&url, &HttpRequest::post(body.as_bytes()))?;
        if cancel.is_cancelled() {
            return Ok(String::new());
        }
        let text = String::from_utf8_lossy(&response.body);
        let mut result = String::new();
        for line in text.lines() {
            if cancel.is_cancelled() {
                break;
            }
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(Value::Object(root)) = parse(line) {
                let content = match root.get("message") {
                    Some(Value::Object(message)) => match message.get("content") {
                        Some(Value::String(content)) => Some(content.as_str()),
                        _ => None,
                    },
                    _ => root.get("response").and_then(|value| match value {
                        Value::String(text) => Some(text.as_str()),
                        _ => None,
                    }),
                };
                if let Some(content) = content {
                    result.push_str(content);
                    on_chunk(content);
                }
            }
        }
        if result.is_empty() {
            if let Ok(Value::Object(root)) = parse(&text) {
                if let Some(Value::Object(message)) = root.get("message") {
                    if let Some(Value::String(content)) = message.get("content") {
                        result = content.clone();
                        on_chunk(content);
                    }
                }
            }
        }
        Ok(result)
    }
}

mod super_json {
    pub use crate::json::Value;
}
