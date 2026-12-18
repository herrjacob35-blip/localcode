// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod inline;
pub mod myers;
pub mod patch;
pub mod view;

/// Public scaffold for the diff module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
