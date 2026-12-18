// SPDX-License-Identifier: Apache-2.0
//! Widget Gallery module for localcode.

/// Public scaffold for the widget gallery module.
#[derive(Debug, Default)]
pub struct WidgetGallery;

fn main() {
    println!("Widget gallery will be available after the UI phase.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::WidgetGallery;
    }
}
