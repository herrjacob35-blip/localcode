// SPDX-License-Identifier: Apache-2.0
//! Bitmap glyph storage.

use crate::gfx::image::Image;

/// A glyph bitmap and layout metrics.
#[derive(Debug, Clone)]
pub struct Glyph {
    /// One-pixel-alpha bitmap.
    pub bitmap: Image,
    /// Horizontal displacement before drawing.
    pub bearing_x: i32,
    /// Vertical displacement from baseline.
    pub bearing_y: i32,
    /// Horizontal advance in source pixels.
    pub advance: u32,
}

impl Glyph {
    /// Creates a glyph whose bitmap exactly matches its dimensions.
    pub fn new(
        width: u32,
        height: u32,
        pixels: Vec<crate::gfx::color::Color>,
        bearing_x: i32,
        bearing_y: i32,
        advance: u32,
    ) -> crate::error::Result<Self> {
        Ok(Self {
            bitmap: Image::new(width, height, pixels)?,
            bearing_x,
            bearing_y,
            advance,
        })
    }

    /// Returns the source bitmap dimensions.
    pub fn size(&self) -> (u32, u32) {
        self.bitmap.size()
    }

    /// Returns the horizontal advance in source pixels.
    pub const fn advance(&self) -> u32 {
        self.advance
    }
}

/// Compact 5x7 bit pattern used by the original ASCII font.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pattern7 {
    /// Seven rows, least-significant five bits used per row.
    pub rows: [u8; 7],
}

impl Pattern7 {
    /// Creates a pattern from seven five-bit rows.
    pub const fn new(rows: [u8; 7]) -> Self {
        Self { rows }
    }

    /// Returns whether a source pixel is occupied.
    pub const fn pixel(self, x: u32, y: u32) -> bool {
        if x >= 5 || y >= 7 {
            false
        } else {
            self.rows[y as usize] & (1 << (4 - x)) != 0
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn compact_patterns_validate_bits_and_bounds() {
        let pattern = super::Pattern7::new([0, 4, 4, 31, 4, 4, 0]);
        assert!(pattern.pixel(2, 3));
        assert!(!pattern.pixel(0, 0));
        assert!(!pattern.pixel(5, 0));
    }
}
