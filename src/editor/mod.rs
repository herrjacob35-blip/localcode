// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod bracket_match;
pub mod buffer;
pub mod comment;
pub mod cursor;
pub mod document;
pub mod encoding;
pub mod folding;
pub mod gutter;
pub mod history;
pub mod indent;
pub mod keymap;
pub mod large_file;
pub mod line_ending;
pub mod line_index;
pub mod multi_cursor;
pub mod replace;
pub mod search;
pub mod selection;
pub mod session;
pub mod view;
pub mod whitespace;
pub mod word_boundary;

pub use buffer::Buffer;
pub use history::{Edit, History};
pub use line_index::LineIndex;
