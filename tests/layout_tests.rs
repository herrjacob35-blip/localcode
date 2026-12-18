// SPDX-License-Identifier: Apache-2.0
//! Layout Tests module for localcode.

/// Public scaffold for the layout tests module.
#[derive(Debug, Default)]
pub struct LayoutTests;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::LayoutTests;
    }
}
