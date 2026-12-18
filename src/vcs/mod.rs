// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod git_cli;
pub mod gutter_marks;
pub mod status;

/// Public scaffold for the vcs module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
