// SPDX-License-Identifier: Apache-2.0
//! YAML key, scalar, and comment lexer.

use super::highlighter::lex_words;
use super::state::LexState;
use super::token::{Span, TokenKind};

pub const KEYWORDS: &[&str] = &["true", "false", "null", "yes", "no", "on", "off", "~"];

pub fn lex(line: &str, state: LexState) -> (Vec<Span>, LexState) {
    let (mut spans, end) = lex_words(line, state, KEYWORDS, &[], Some("#"), false);
    if let Some(colon) = line.find(':') {
        let key_end = line[..colon].trim_end().len();
        if key_end > 0 {
            spans.push(Span {
                start: 0,
                end: key_end,
                kind: TokenKind::Attribute,
            });
        }
    }
    (spans, end)
}
