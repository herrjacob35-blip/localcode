// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod blit;
pub mod color;
pub mod damage;
pub mod framebuffer;
pub mod geometry;
pub mod icons;
pub mod image;
pub mod painter;

/// Public scaffold for the gfx module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
