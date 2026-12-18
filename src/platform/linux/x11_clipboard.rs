// SPDX-License-Identifier: Apache-2.0
//! X11 Clipboard module for localcode.

/// Public scaffold for the x11 clipboard module.
#[derive(Debug, Default)]
pub struct X11Clipboard;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::X11Clipboard;
    }
}
