// SPDX-License-Identifier: Apache-2.0
//! Selection and project context assembly.

use super::budget;
use super::safety;

#[derive(Debug, Clone, Default)]
pub struct AiContext {
    pub file_name: Option<String>,
    pub selection: Option<String>,
    pub snippets: Vec<String>,
}

impl AiContext {
    pub fn preview(&self, max_chars: usize) -> String {
        let mut text = String::new();
        if let Some(file_name) = &self.file_name {
            text.push_str(&format!("File: {file_name}\n"));
        }
        if let Some(selection) = &self.selection {
            text.push_str("Selection:\n");
            text.push_str(&safety::delimit(selection));
            text.push('\n');
        }
        for snippet in &self.snippets {
            text.push_str("Snippet:\n");
            text.push_str(&safety::delimit(snippet));
            text.push('\n');
        }
        budget::truncate_to_chars(&text, max_chars).to_owned()
    }
}
