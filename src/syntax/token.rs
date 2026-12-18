// SPDX-License-Identifier: Apache-2.0
//! Syntax token kinds and source spans.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Keyword,
    Type,
    Identifier,
    String,
    Number,
    Comment,
    Operator,
    Punctuation,
    Attribute,
    Heading,
    Link,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: TokenKind,
}
