// SPDX-License-Identifier: Apache-2.0
//! Chat prompt assembly.

use super::session::{ChatMessage, ChatRole};

pub fn render(messages: &[ChatMessage]) -> String {
    let mut text = String::new();
    for message in messages {
        let role = match message.role {
            ChatRole::System => "system",
            ChatRole::User => "user",
            ChatRole::Assistant => "assistant",
        };
        text.push_str(&format!("{role}: {}\n", message.content));
    }
    text
}
