// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod clipboard;
pub mod dpi;
pub mod ffi;
pub mod input;
pub mod window;

/// Public scaffold for the windows module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
