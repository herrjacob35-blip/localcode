// SPDX-License-Identifier: Apache-2.0
//! Markdown heading, emphasis, code, and link lexer.

use super::state::LexState;
use super::token::{Span, TokenKind};

pub fn lex(line: &str, _state: LexState) -> (Vec<Span>, LexState) {
    let mut spans = Vec::new();
    let trim = line.trim_start();
    let leading = line.len() - trim.len();
    if trim.starts_with('#') {
        spans.push(Span {
            start: leading,
            end: line.len(),
            kind: TokenKind::Heading,
        });
    } else {
        if let Some(start) = line.find('`') {
            if let Some(relative) = line[start + 1..].find('`') {
                spans.push(Span {
                    start,
                    end: start + relative + 2,
                    kind: TokenKind::String,
                });
            }
        }
        if let Some(open) = line.find('[') {
            if let Some(close) = line[open..].find(']') {
                spans.push(Span {
                    start: open,
                    end: open + close + 1,
                    kind: TokenKind::Link,
                });
            }
        }
        if spans.is_empty() {
            spans.push(Span {
                start: 0,
                end: line.chars().count(),
                kind: TokenKind::Plain,
            });
        }
    }
    (spans, LexState::Normal)
}
