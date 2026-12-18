// SPDX-License-Identifier: Apache-2.0
//! Font Tests module for localcode.

#[cfg(test)]
mod tests {
    #[test]
    fn every_printable_ascii_glyph_rasterizes_at_multiple_sizes() {
        for size in [8, 16, 32] {
            let rasterizer = localcode::font::Rasterizer::new(size).expect("rasterizer");
            for character in ' '..='~' {
                let glyph = rasterizer.rasterize(character).expect("ASCII glyph");
                assert_eq!(glyph.size().1, size);
                assert!(glyph.advance() >= 4);
            }
        }
    }

    #[test]
    fn fallback_is_bounded_and_cache_is_reusable() {
        let mut cache = localcode::font::GlyphCache::new(16).expect("glyph cache");
        let first = cache.get('\u{10ffff}').expect("fallback").advance;
        let second = cache.get('\u{10ffff}').expect("cached fallback").advance;
        assert_eq!(first, second);
        assert_eq!(cache.len(), 1);
    }
}
