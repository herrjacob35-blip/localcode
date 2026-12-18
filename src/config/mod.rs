// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod keybindings;
pub mod migrate;
pub mod parser;
pub mod schema;
pub mod settings;
pub mod theme_loader;

/// Public scaffold for the config module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
