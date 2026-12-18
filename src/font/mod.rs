// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod cache;
pub mod data_ascii;
pub mod data_fallback;
pub mod data_latin1;
pub mod data_symbols;
pub mod glyph;
pub mod metrics;
pub mod rasterizer;
pub mod width;

pub use cache::GlyphCache;
pub use glyph::{Glyph, Pattern7};
pub use metrics::FontMetrics;
pub use rasterizer::Rasterizer;

/// Public scaffold for the font module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
