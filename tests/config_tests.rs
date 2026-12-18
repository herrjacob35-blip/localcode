// SPDX-License-Identifier: Apache-2.0
//! Config Tests module for localcode.

/// Public scaffold for the config tests module.
#[derive(Debug, Default)]
pub struct ConfigTests;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::ConfigTests;
    }
}
