// SPDX-License-Identifier: Apache-2.0
//! Plain-text lexer.

use super::state::LexState;
use super::token::{Span, TokenKind};

pub fn lex(line: &str, _state: LexState) -> (Vec<Span>, LexState) {
    if line.is_empty() {
        (Vec::new(), LexState::Normal)
    } else {
        (
            vec![Span {
                start: 0,
                end: line.chars().count(),
                kind: TokenKind::Plain,
            }],
            LexState::Normal,
        )
    }
}
