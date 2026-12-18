// SPDX-License-Identifier: Apache-2.0
//! RGBA colors used by the software renderer.

/// An 8-bit, straight-alpha color.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Opacity channel.
    pub a: u8,
}

impl Color {
    /// Fully transparent black.
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    /// Opaque black.
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// Opaque white.
    pub const WHITE: Self = Self::rgb(255, 255, 255);

    /// Creates an opaque RGB color.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Creates an RGBA color.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Composites this source color over a destination using straight alpha.
    pub fn over(self, destination: Self) -> Self {
        let source_alpha = u64::from(self.a);
        let destination_alpha = u64::from(destination.a);
        let inverse_source = 255 - source_alpha;
        let output_alpha_numerator = source_alpha * 255 + destination_alpha * inverse_source;
        if output_alpha_numerator == 0 {
            return Self::TRANSPARENT;
        }
        let channel = |source: u8, target: u8| {
            let premultiplied = u64::from(source) * source_alpha * 255
                + u64::from(target) * destination_alpha * inverse_source;
            ((premultiplied + output_alpha_numerator / 2) / output_alpha_numerator) as u8
        };
        Self::rgba(
            channel(self.r, destination.r),
            channel(self.g, destination.g),
            channel(self.b, destination.b),
            ((output_alpha_numerator + 127) / 255) as u8,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Color;

    #[test]
    fn alpha_blending_handles_transparent_and_opaque_sources() {
        let background = Color::rgb(20, 40, 60);
        assert_eq!(Color::rgba(255, 0, 0, 0).over(background), background);
        assert_eq!(
            Color::rgba(255, 0, 0, 255).over(background),
            Color::rgb(255, 0, 0)
        );
        assert_eq!(Color::rgba(255, 0, 0, 128).over(Color::BLACK).r, 128);
        assert_eq!(
            Color::rgba(12, 34, 56, 128).over(Color::TRANSPARENT),
            Color::rgba(12, 34, 56, 128)
        );
    }
}
