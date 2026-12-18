// SPDX-License-Identifier: Apache-2.0
//! Comment module for localcode.

/// Public scaffold for the comment module.
#[derive(Debug, Default)]
pub struct Comment;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Comment;
    }
}
