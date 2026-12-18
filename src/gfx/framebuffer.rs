// SPDX-License-Identifier: Apache-2.0
//! Bounded, resizable software framebuffer.

use crate::error::{Error, Result};

use super::color::Color;

/// Maximum framebuffer storage, preventing unreasonable display allocations.
pub const MAX_FRAMEBUFFER_BYTES: usize = 256 * 1024 * 1024;

/// A row-major RGBA pixel surface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Framebuffer {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Framebuffer {
    /// Allocates a transparent framebuffer after validating its storage size.
    pub fn new(width: u32, height: u32) -> Result<Self> {
        let pixel_count = usize::try_from(width)
            .ok()
            .and_then(|width| {
                usize::try_from(height)
                    .ok()
                    .and_then(|height| width.checked_mul(height))
            })
            .ok_or_else(|| Error::new("framebuffer dimensions exceed supported limits"))?;
        let byte_count = pixel_count
            .checked_mul(std::mem::size_of::<Color>())
            .ok_or_else(|| Error::new("framebuffer dimensions exceed supported limits"))?;
        if byte_count > MAX_FRAMEBUFFER_BYTES {
            return Err(Error::new("framebuffer exceeds the 256 MiB size limit"));
        }
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(pixel_count).map_err(|error| {
            Error::new(format!("could not allocate framebuffer storage: {error}"))
        })?;
        pixels.resize(pixel_count, Color::TRANSPARENT);
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Returns the surface dimensions.
    pub const fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Returns the total number of pixels.
    pub fn len(&self) -> usize {
        self.pixels.len()
    }

    /// Returns whether the surface has no pixels.
    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }

    /// Returns the immutable row-major pixel storage.
    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    /// Returns the mutable row-major pixel storage.
    pub fn pixels_mut(&mut self) -> &mut [Color] {
        &mut self.pixels
    }

    /// Reads one pixel if the coordinate is inside the surface.
    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        self.index(x, y).map(|index| self.pixels[index])
    }

    /// Writes one pixel if the coordinate is inside the surface.
    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) -> bool {
        let Some(index) = self.index(x, y) else {
            return false;
        };
        self.pixels[index] = color;
        true
    }

    /// Reallocates the surface and clears all pixels.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        let replacement = Self::new(width, height)?;
        *self = replacement;
        Ok(())
    }

    fn index(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        usize::try_from(y)
            .ok()?
            .checked_mul(usize::try_from(self.width).ok()?)?
            .checked_add(usize::try_from(x).ok()?)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn allocation_resize_and_bounds_are_checked() {
        let mut fb = super::Framebuffer::new(3, 2).expect("framebuffer allocation");
        assert_eq!(fb.size(), (3, 2));
        assert!(fb.set_pixel(2, 1, crate::gfx::color::Color::WHITE));
        assert_eq!(fb.pixel(2, 1), Some(crate::gfx::color::Color::WHITE));
        assert!(!fb.set_pixel(3, 1, crate::gfx::color::Color::WHITE));
        fb.resize(1, 1).expect("resize");
        assert_eq!(fb.len(), 1);
        assert_eq!(fb.pixel(0, 0), Some(crate::gfx::color::Color::TRANSPARENT));
    }

    #[test]
    fn rejects_oversized_storage_before_allocating() {
        assert!(super::Framebuffer::new(u32::MAX, u32::MAX).is_err());
    }
}
