// SPDX-License-Identifier: Apache-2.0
//! X11 Window module for localcode.

/// Public scaffold for the x11 window module.
#[derive(Debug, Default)]
pub struct X11Window;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::X11Window;
    }
}
