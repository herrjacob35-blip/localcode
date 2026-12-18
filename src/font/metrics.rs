// SPDX-License-Identifier: Apache-2.0
//! Font metrics independent of individual glyph caches.

/// Line and glyph layout measurements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontMetrics {
    /// Logical pixels between baselines.
    pub line_height: u32,
    /// Distance from baseline to top of an ascent glyph.
    pub ascent: u32,
    /// Distance below the baseline reserved for descent.
    pub descent: u32,
    /// Nominal horizontal advance for one source glyph.
    pub advance: u32,
}

impl FontMetrics {
    /// Computes metrics for a requested pixel size.
    pub const fn for_size(size: u32) -> Self {
        let size = if size < 8 { 8 } else { size };
        let ascent = (size * 7).div_ceil(8);
        let descent_remaining = size.saturating_sub(ascent);
        let descent = if descent_remaining < 1 {
            1
        } else {
            descent_remaining
        };
        let advance_raw = (size * 5 + 3) / 7;
        let advance = if advance_raw < 4 { 4 } else { advance_raw };
        Self {
            line_height: size,
            ascent,
            descent,
            advance,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn metrics_scale_from_a_supported_size() {
        let metrics = super::FontMetrics::for_size(16);
        assert_eq!(metrics.line_height, 16);
        assert_eq!(metrics.ascent, 14);
        assert_eq!(metrics.descent, 2);
        assert_eq!(metrics.advance, 11);
    }

    #[test]
    fn metrics_never_return_zero_height() {
        let metrics = super::FontMetrics::for_size(0);
        assert!(metrics.line_height >= 8);
        assert!(metrics.advance >= 4);
    }
}
