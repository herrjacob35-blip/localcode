// SPDX-License-Identifier: Apache-2.0
//! Window Demo module for localcode.

/// Public scaffold for the window demo module.
#[derive(Debug, Default)]
pub struct WindowDemo;

fn main() {
    println!("Window demo will be available after the platform phase.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::WindowDemo;
    }
}
