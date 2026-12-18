// SPDX-License-Identifier: Apache-2.0
//! Local-only conversation history.

use std::path::Path;

use crate::error::{Error, Result};
use crate::fs::atomic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatRole {
    System,
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub content: String,
}

#[derive(Debug, Clone, Default)]
pub struct AiSession {
    pub messages: Vec<ChatMessage>,
}

impl AiSession {
    pub fn push(&mut self, role: ChatRole, content: impl Into<String>) {
        self.messages.push(ChatMessage {
            role,
            content: content.into(),
        });
        if self.messages.len() > 4096 {
            self.messages.remove(0);
        }
    }
    pub fn save(&self, state_dir: &Path) -> Result<()> {
        let mut text = String::from("[");
        for (index, message) in self.messages.iter().enumerate() {
            if index > 0 {
                text.push(',');
            }
            let role = match message.role {
                ChatRole::System => "system",
                ChatRole::User => "user",
                ChatRole::Assistant => "assistant",
            };
            text.push_str(&format!(
                "{{\"role\":\"{role}\",\"content\":\"{}\"}}",
                escape_json(&message.content)
            ));
        }
        text.push(']');
        std::fs::create_dir_all(state_dir)?;
        atomic::atomic_write(&state_dir.join("ai-history.json"), text.as_bytes())
    }
    pub fn delete_all(state_dir: &Path) -> Result<()> {
        let path = state_dir.join("ai-history.json");
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(Error::from(error).context("could not delete AI history")),
        }
    }
}

fn escape_json(text: &str) -> String {
    text.chars()
        .flat_map(|character| match character {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            '\n' => vec!['\\', 'n'],
            '\r' => vec!['\\', 'r'],
            '\t' => vec!['\\', 't'],
            character => vec![character],
        })
        .collect()
}
