// SPDX-License-Identifier: Apache-2.0
//! Explain/fix/refactor/document/test prompt templates.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateAction {
    Explain,
    Fix,
    Refactor,
    Document,
    Test,
}

pub fn render(action: TemplateAction, language: &str, selection: &str) -> String {
    let instruction = match action {
        TemplateAction::Explain => "Explain the following code clearly.",
        TemplateAction::Fix => {
            "Fix bugs in the following code. Return only a replacement for the code."
        }
        TemplateAction::Refactor => "Refactor the following code without changing behavior.",
        TemplateAction::Document => "Add concise documentation to the following code.",
        TemplateAction::Test => "Write focused tests for the following code.",
    };
    format!("{instruction}\nLanguage: {language}\n<selection>\n{selection}\n</selection>")
}
