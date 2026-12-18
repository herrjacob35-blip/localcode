// SPDX-License-Identifier: Apache-2.0
//! Inline module for localcode.

/// Public scaffold for the inline module.
#[derive(Debug, Default)]
pub struct Inline;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Inline;
    }
}
