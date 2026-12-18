// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod actions;
pub mod backend;
pub mod budget;
pub mod cancel;
pub mod completion;
pub mod context;
pub mod context_preview;
pub mod llamacpp;
pub mod models;
pub mod ollama;
pub mod panel;
pub mod prompt;
pub mod safety;
pub mod session;
pub mod templates;

/// Public scaffold for the ai module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
