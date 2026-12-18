// SPDX-License-Identifier: Apache-2.0
//! Owned RGBA image data for software blitting.

use crate::error::{Error, Result};

use super::color::Color;
use super::framebuffer::MAX_FRAMEBUFFER_BYTES;

/// A bounded row-major image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Image {
    /// Creates an image when pixel count exactly matches its dimensions.
    pub fn new(width: u32, height: u32, pixels: Vec<Color>) -> Result<Self> {
        let expected = usize::try_from(width)
            .ok()
            .and_then(|width| {
                usize::try_from(height)
                    .ok()
                    .and_then(|height| width.checked_mul(height))
            })
            .ok_or_else(|| Error::new("image dimensions exceed supported limits"))?;
        let byte_count = expected
            .checked_mul(std::mem::size_of::<Color>())
            .ok_or_else(|| Error::new("image dimensions exceed supported limits"))?;
        if byte_count > MAX_FRAMEBUFFER_BYTES {
            return Err(Error::new("image exceeds the 256 MiB size limit"));
        }
        if pixels.len() != expected {
            return Err(Error::new(
                "image pixel count does not match its dimensions",
            ));
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Returns image dimensions.
    pub const fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Returns the image's row-major pixels.
    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn image_rejects_mismatched_pixel_counts() {
        assert!(super::Image::new(2, 2, vec![crate::gfx::color::Color::BLACK; 3]).is_err());
        assert_eq!(
            super::Image::new(1, 1, vec![crate::gfx::color::Color::WHITE])
                .expect("valid image")
                .size(),
            (1, 1)
        );
    }
}
