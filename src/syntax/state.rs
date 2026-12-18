// SPDX-License-Identifier: Apache-2.0
//! Per-line incremental lexer state.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LexState {
    #[default]
    Normal,
    BlockComment,
    DoubleQuoted,
    SingleQuoted,
    BacktickQuoted,
}
