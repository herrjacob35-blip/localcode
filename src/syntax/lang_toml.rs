// SPDX-License-Identifier: Apache-2.0
//! TOML key, table, literal, and comment lexer.

use super::highlighter::lex_words;
use super::state::LexState;
use super::token::{Span, TokenKind};

pub const KEYWORDS: &[&str] = &["true", "false"];

pub fn lex(line: &str, state: LexState) -> (Vec<Span>, LexState) {
    let (mut spans, end) = lex_words(line, state, KEYWORDS, &[], Some("#"), false);
    let text = line.trim_start();
    if text.starts_with('[') {
        if let Some(close) = line.find(']') {
            spans.push(Span {
                start: line.find('[').unwrap_or(0),
                end: close + 1,
                kind: TokenKind::Attribute,
            });
        }
    }
    (spans, end)
}
