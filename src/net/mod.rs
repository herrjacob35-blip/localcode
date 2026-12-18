// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod chunked;
pub mod http;
pub mod limits;
pub mod loopback;
pub mod stream;
pub mod timeouts;
pub mod url;

/// Public scaffold for the net module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
