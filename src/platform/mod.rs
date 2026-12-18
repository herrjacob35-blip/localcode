// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod clipboard;
pub mod cursor_icon;
pub mod dpi;
pub mod event;
pub mod fsync;
pub mod process;

/// Public scaffold for the platform module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
