// SPDX-License-Identifier: Apache-2.0
//! Shell keyword, variable, and comment lexer.

use super::highlighter::lex_words;
use super::state::LexState;
use super::token::{Span, TokenKind};

pub const KEYWORDS: &[&str] = &[
    "if", "then", "else", "elif", "fi", "for", "while", "until", "in", "do", "done", "case",
    "esac", "function", "select", "time", "coproc", "return", "exit", "local", "export",
    "readonly", "declare", "unset",
];

pub fn lex(line: &str, state: LexState) -> (Vec<Span>, LexState) {
    let (mut spans, end) = lex_words(line, state, KEYWORDS, &[], Some("#"), false);
    let chars: Vec<char> = line.chars().collect();
    for (index, character) in chars.iter().enumerate() {
        if *character == '$' {
            spans.push(Span {
                start: index,
                end: (index + 1).min(chars.len()),
                kind: TokenKind::Attribute,
            });
        }
    }
    (spans, end)
}
