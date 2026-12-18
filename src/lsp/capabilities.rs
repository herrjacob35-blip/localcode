// SPDX-License-Identifier: Apache-2.0
//! Minimal LSP capability negotiation state.

use crate::json::Value;

#[derive(Debug, Clone, Default)]
pub struct Capabilities {
    pub hover: bool,
    pub definition: bool,
    pub completion: bool,
    pub diagnostics: bool,
}

impl Capabilities {
    pub fn from_initialize_result(value: &Value) -> Self {
        let mut result = Self::default();
        if let Value::Object(root) = value {
            if let Some(Value::Object(capabilities)) = root.get("capabilities") {
                result.hover = capabilities.contains_key("hoverProvider");
                result.definition = capabilities.contains_key("definitionProvider");
                result.completion = capabilities.contains_key("completionProvider");
                result.diagnostics = true;
            }
        }
        result
    }
}
