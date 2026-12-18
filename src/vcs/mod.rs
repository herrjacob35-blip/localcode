// SPDX-License-Identifier: Apache-2.0
//! Read-only optional Git integration.

pub mod git_cli;
pub mod gutter_marks;
pub mod status;

pub use status::{GitStatus, GitStatusEntry};
