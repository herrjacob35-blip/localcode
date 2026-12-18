// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod parser;
pub mod pointer;
pub mod value;
pub mod writer;

/// Public scaffold for the json module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
