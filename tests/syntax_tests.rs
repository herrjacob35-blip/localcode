// SPDX-License-Identifier: Apache-2.0
//! Syntax Tests module for localcode.

/// Public scaffold for the syntax tests module.
#[derive(Debug, Default)]
pub struct SyntaxTests;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::SyntaxTests;
    }
}
