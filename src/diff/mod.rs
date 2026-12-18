// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod inline;
pub mod myers;
pub mod patch;
pub mod view;

pub use inline::{inline_diff, InlineOp};
pub use myers::{diff_lines, DiffOp};
pub use patch::{Hunk, PatchDecision};
