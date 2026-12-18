// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod x11_atoms;
pub mod x11_auth;
pub mod x11_clipboard;
pub mod x11_input;
pub mod x11_keymap;
pub mod x11_window;
pub mod x11_wire;

/// Public scaffold for the linux module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
