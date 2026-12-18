// SPDX-License-Identifier: Apache-2.0
//! C/C++ keyword lexer.

use super::highlighter::lex_words;
use super::state::LexState;
use super::token::Span;

pub const KEYWORDS: &[&str] = &[
    "auto",
    "break",
    "case",
    "char",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extern",
    "float",
    "for",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "register",
    "restrict",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "struct",
    "switch",
    "typedef",
    "union",
    "unsigned",
    "void",
    "volatile",
    "while",
    "class",
    "namespace",
    "template",
    "typename",
    "public",
    "private",
    "protected",
];
pub const TYPES: &[&str] = &[
    "bool", "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t",
    "uint64_t", "size_t", "FILE", "std", "string", "vector",
];

pub fn lex(line: &str, state: LexState) -> (Vec<Span>, LexState) {
    lex_words(line, state, KEYWORDS, TYPES, Some("//"), true)
}
