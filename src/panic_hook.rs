// SPDX-License-Identifier: Apache-2.0
//! Panic Hook module for localcode.

/// Public scaffold for the panic hook module.
#[derive(Debug, Default)]
pub struct PanicHook;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::PanicHook;
    }
}
