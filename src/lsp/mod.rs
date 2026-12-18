// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod capabilities;
pub mod client;
pub mod diagnostics;
pub mod features;
pub mod jsonrpc;
pub mod transport;

/// Public scaffold for the lsp module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
