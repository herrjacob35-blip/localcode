// SPDX-License-Identifier: Apache-2.0
//! Http Tests module for localcode.

/// Public scaffold for the http tests module.
#[derive(Debug, Default)]
pub struct HttpTests;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::HttpTests;
    }
}
