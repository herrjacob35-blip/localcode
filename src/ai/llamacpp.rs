// SPDX-License-Identifier: Apache-2.0
//! llama.cpp OpenAI-compatible local HTTP backend.

use std::collections::BTreeMap;

use crate::error::Result;
use crate::json::{parse, write, Value};
use crate::net::{HttpClient, HttpRequest, Url};

use super::backend::LocalBackend;
use super::cancel::CancelToken;
use super::models::ModelInfo;

#[derive(Debug, Clone)]
pub struct LlamaCpp {
    pub base_url: Url,
    pub client: HttpClient,
}

impl LlamaCpp {
    pub fn new(host: &str, port: u16) -> crate::error::Result<Self> {
        Ok(Self {
            base_url: Url::parse(&format!("http://{host}:{port}"))?,
            client: HttpClient::default(),
        })
    }
}

impl LocalBackend for LlamaCpp {
    fn name(&self) -> &str {
        "llama.cpp"
    }
    fn health(&mut self) -> Result<bool> {
        let mut url = self.base_url.clone();
        url.path = "/v1/models".to_owned();
        Ok(self.client.request(&url, &HttpRequest::get()).is_ok())
    }
    fn list_models(&mut self) -> Result<Vec<ModelInfo>> {
        let mut url = self.base_url.clone();
        url.path = "/v1/models".to_owned();
        let response = self.client.request(&url, &HttpRequest::get())?;
        let value = parse(&String::from_utf8_lossy(&response.body))?;
        let mut models = Vec::new();
        if let Value::Object(root) = value {
            if let Some(Value::Array(entries)) = root.get("data") {
                for entry in entries {
                    if let Value::Object(entry) = entry {
                        if let Some(Value::String(id)) = entry.get("id") {
                            models.push(ModelInfo {
                                id: id.clone(),
                                name: id.clone(),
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
        message.insert("role".to_owned(), Value::String("user".to_owned()));
        message.insert("content".to_owned(), Value::String(prompt.to_owned()));
        let mut body = BTreeMap::new();
        body.insert("model".to_owned(), Value::String(model.to_owned()));
        body.insert(
            "messages".to_owned(),
            Value::Array(vec![Value::Object(message)]),
        );
        body.insert("stream".to_owned(), Value::Bool(false));
        let body = write(&Value::Object(body))?;
        let mut url = self.base_url.clone();
        url.path = "/v1/chat/completions".to_owned();
        let response = self
            .client
            .request(&url, &HttpRequest::post(body.as_bytes()))?;
        if cancel.is_cancelled() {
            return Ok(String::new());
        }
        let value = parse(&String::from_utf8_lossy(&response.body))?;
        let mut result = String::new();
        if let Value::Object(root) = value {
            if let Some(Value::Array(choices)) = root.get("choices") {
                if let Some(Value::Object(choice)) = choices.first() {
                    if let Some(Value::Object(message)) = choice.get("message") {
                        if let Some(Value::String(content)) = message.get("content") {
                            result = content.clone();
                            on_chunk(content);
                        }
                    }
                }
            }
        }
        Ok(result)
    }
}
