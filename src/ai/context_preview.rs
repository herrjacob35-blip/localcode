// SPDX-License-Identifier: Apache-2.0
//! Exact context preview before sending.

use super::context::AiContext;

#[derive(Debug, Clone, Default)]
pub struct ContextPreview {
    pub approved: bool,
    pub text: String,
}

impl ContextPreview {
    pub fn from_context(context: &AiContext, max_chars: usize) -> Self {
        Self {
            approved: false,
            text: context.preview(max_chars),
        }
    }
}
