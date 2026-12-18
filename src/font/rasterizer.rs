// SPDX-License-Identifier: Apache-2.0
//! Nearest-neighbor rasterization of the original bitmap patterns.

use crate::gfx::color::Color;
use crate::gfx::geometry::Point;

use super::glyph::{Glyph, Pattern7};
use super::metrics::FontMetrics;
use super::{data_ascii, data_fallback, data_latin1, data_symbols};

/// A bounded rasterizer for one requested size.
#[derive(Debug, Clone, Copy)]
pub struct Rasterizer {
    size: u32,
}

impl Rasterizer {
    /// Creates a rasterizer for a pixel size between 8 and 96.
    pub fn new(size: u32) -> crate::error::Result<Self> {
        if !(8..=96).contains(&size) {
            return Err(crate::error::Error::new(
                "font size must be between 8 and 96 pixels",
            ));
        }
        Ok(Self { size })
    }

    /// Returns the configured size.
    pub const fn size(&self) -> u32 {
        self.size
    }

    /// Rasterizes one Unicode scalar from the original bitmap data.
    pub fn rasterize(&self, character: char) -> crate::error::Result<Glyph> {
        let pattern = pattern_for(character);
        let width = ((self.size * 5 + 3) / 7).max(5);
        let height = self.size;
        let mut pixels = Vec::new();
        let pixel_count = width
            .checked_mul(height)
            .ok_or_else(|| crate::error::Error::new("glyph dimensions overflow"))?;
        let pixel_count_usize = usize::try_from(pixel_count)
            .map_err(|_| crate::error::Error::new("glyph dimensions overflow"))?;
        pixels
            .try_reserve_exact(pixel_count_usize)
            .map_err(|error| {
                crate::error::Error::new(format!("could not allocate glyph bitmap: {error}"))
            })?;
        pixels.resize(pixel_count_usize, Color::TRANSPARENT);
        for y in 0..height {
            let source_y = ((y as u64 * 7) / u64::from(height)).min(6) as u32;
            for x in 0..width {
                let source_x = ((x as u64 * 5) / u64::from(width)).min(4) as u32;
                if pattern.pixel(source_x, source_y) {
                    pixels[(y * width + x) as usize] = Color::WHITE;
                }
            }
        }
        let metrics = FontMetrics::for_size(self.size);
        Glyph::new(
            width,
            height,
            pixels,
            0,
            -i32::try_from(metrics.ascent).unwrap_or(i32::MAX),
            metrics.advance,
        )
    }

    /// Returns the font metrics for this size.
    pub const fn metrics(&self) -> FontMetrics {
        FontMetrics::for_size(self.size)
    }

    /// Draws a rasterized glyph into a framebuffer with a solid foreground.
    pub fn draw(
        &self,
        framebuffer: &mut crate::gfx::framebuffer::Framebuffer,
        origin: Point,
        glyph: &Glyph,
        foreground: Color,
    ) {
        let (frame_width, frame_height) = framebuffer.size();
        let (glyph_width, glyph_height) = glyph.size();
        for y in 0..glyph_height {
            let target_y = origin.y + glyph.bearing_y + i32::try_from(y).unwrap_or(i32::MAX);
            if target_y < 0 || target_y >= i32::try_from(frame_height).unwrap_or(i32::MAX) {
                continue;
            }
            for x in 0..glyph_width {
                let target_x = origin.x + glyph.bearing_x + i32::try_from(x).unwrap_or(i32::MAX);
                if target_x < 0 || target_x >= i32::try_from(frame_width).unwrap_or(i32::MAX) {
                    continue;
                }
                let pixel = glyph.bitmap.pixels()[y as usize * glyph_width as usize + x as usize];
                if pixel.a != 0 {
                    let _ = framebuffer.set_pixel(target_x as u32, target_y as u32, foreground);
                }
            }
        }
    }
}

fn pattern_for(character: char) -> Pattern7 {
    data_ascii::pattern(character)
        .or_else(|| data_symbols::pattern(character))
        .or_else(|| data_latin1::pattern(character))
        .unwrap_or_else(data_fallback::pattern)
}

#[cfg(test)]
mod tests {
    #[test]
    fn rasterizes_original_ascii_at_three_sizes() {
        for size in [8, 16, 32] {
            let rasterizer = super::Rasterizer::new(size).expect("font size");
            let glyph = rasterizer.rasterize('A').expect("glyph");
            assert_eq!(glyph.size().1, size);
            assert!(glyph.size().0 >= 5);
            assert_eq!(rasterizer.metrics().line_height, size);
        }
    }

    #[test]
    fn unsupported_characters_use_the_fallback() {
        let rasterizer = super::Rasterizer::new(16).expect("font size");
        let fallback = rasterizer.rasterize('\u{10ffff}').expect("fallback");
        assert!(fallback.size().0 >= 5);
    }

    #[test]
    fn rejects_sizes_outside_the_supported_range() {
        assert!(super::Rasterizer::new(7).is_err());
        assert!(super::Rasterizer::new(97).is_err());
    }
}
