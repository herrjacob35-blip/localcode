// SPDX-License-Identifier: Apache-2.0
//! Python keyword lexer.

use super::highlighter::lex_words;
use super::state::LexState;
use super::token::Span;

pub const KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif",
    "else", "except", "False", "finally", "for", "from", "global", "if", "import", "in", "is",
    "lambda", "None", "nonlocal", "not", "or", "pass", "raise", "return", "True", "try", "while",
    "with", "yield",
];
pub const TYPES: &[&str] = &[
    "bool", "bytes", "dict", "float", "int", "list", "object", "set", "str", "tuple",
];

pub fn lex(line: &str, state: LexState) -> (Vec<Span>, LexState) {
    lex_words(line, state, KEYWORDS, TYPES, Some("#"), true)
}
