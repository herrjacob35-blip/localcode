// SPDX-License-Identifier: Apache-2.0
//! Loopback module for localcode.

/// Public scaffold for the loopback module.
#[derive(Debug, Default)]
pub struct Loopback;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Loopback;
    }
}
