// SPDX-License-Identifier: Apache-2.0
//! Rust keyword and type lexer.

use super::highlighter::lex_words;
use super::state::LexState;
use super::token::Span;

pub const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "extern", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "type", "unsafe", "use",
    "where", "while", "dyn",
];
pub const TYPES: &[&str] = &[
    "bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16",
    "u32", "u64", "u128", "usize", "Option", "Result", "String", "Vec",
];

pub fn lex(line: &str, state: LexState) -> (Vec<Span>, LexState) {
    lex_words(line, state, KEYWORDS, TYPES, Some("//"), true)
}
