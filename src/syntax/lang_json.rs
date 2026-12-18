// SPDX-License-Identifier: Apache-2.0
//! JSON key, string, literal, and number lexer.

use super::highlighter::lex_words;
use super::state::LexState;
use super::token::Span;

pub const KEYWORDS: &[&str] = &["true", "false", "null"];

pub fn lex(line: &str, state: LexState) -> (Vec<Span>, LexState) {
    lex_words(line, state, KEYWORDS, &[], None, false)
}
