// SPDX-License-Identifier: Apache-2.0
//! Context module for localcode.

/// Public scaffold for the context module.
#[derive(Debug, Default)]
pub struct Context;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Context;
    }
}
