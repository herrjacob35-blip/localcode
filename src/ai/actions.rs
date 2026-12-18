// SPDX-License-Identifier: Apache-2.0
//! User-visible AI actions and result state.

use super::templates::{render, TemplateAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiAction {
    Explain,
    Fix,
    Refactor,
    Document,
    Test,
}

impl AiAction {
    pub fn prompt(self, language: &str, selection: &str) -> String {
        render(
            match self {
                Self::Explain => TemplateAction::Explain,
                Self::Fix => TemplateAction::Fix,
                Self::Refactor => TemplateAction::Refactor,
                Self::Document => TemplateAction::Document,
                Self::Test => TemplateAction::Test,
            },
            language,
            selection,
        )
    }
}
