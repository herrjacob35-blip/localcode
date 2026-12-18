// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod highlighter;
pub mod lang_c;
pub mod lang_json;
pub mod lang_markdown;
pub mod lang_plain;
pub mod lang_python;
pub mod lang_rust;
pub mod lang_shell;
pub mod lang_toml;
pub mod lang_yaml;
pub mod language;
pub mod state;
pub mod token;

/// Public scaffold for the syntax module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
