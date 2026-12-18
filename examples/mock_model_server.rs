// SPDX-License-Identifier: Apache-2.0
//! Mock Model Server module for localcode.

/// Public scaffold for the mock model server module.
#[derive(Debug, Default)]
pub struct MockModelServer;

fn main() {
    println!("Mock model server is not implemented in the Phase 0 scaffold.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::MockModelServer;
    }
}
