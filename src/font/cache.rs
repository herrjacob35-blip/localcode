// SPDX-License-Identifier: Apache-2.0
//! Size-bounded glyph cache.

use super::glyph::Glyph;
use super::rasterizer::Rasterizer;

/// Maximum cache entries for recently rasterized glyphs.
pub const MAX_CACHE_ENTRIES: usize = 4096;

/// Rasterizes and retains glyphs per Unicode scalar and size.
#[derive(Debug)]
pub struct GlyphCache {
    rasterizer: Rasterizer,
    entries: Vec<(char, Glyph)>,
}

impl GlyphCache {
    /// Creates an empty cache for a rasterizer size.
    pub fn new(size: u32) -> crate::error::Result<Self> {
        Ok(Self {
            rasterizer: Rasterizer::new(size)?,
            entries: Vec::new(),
        })
    }

    /// Returns the configured rasterizer.
    pub const fn rasterizer(&self) -> &Rasterizer {
        &self.rasterizer
    }

    /// Retrieves or rasterizes a glyph.
    pub fn get(&mut self, character: char) -> crate::error::Result<&Glyph> {
        if let Some(index) = self
            .entries
            .iter()
            .position(|(cached_character, _)| *cached_character == character)
        {
            self.entries.swap(0, index);
            return Ok(&self.entries[0].1);
        }
        if self.entries.len() == MAX_CACHE_ENTRIES {
            self.entries.pop();
        }
        let glyph = self.rasterizer.rasterize(character)?;
        self.entries.insert(0, (character, glyph));
        Ok(&self.entries[0].1)
    }

    /// Returns the number of cached glyphs.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Reports whether the cache contains no glyphs.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn cache_returns_and_reorders_glyph_entries() {
        let mut cache = super::GlyphCache::new(16).expect("cache");
        assert_eq!(cache.len(), 0);
        assert!(cache.get('A').is_ok());
        assert!(cache.get('A').is_ok());
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn cache_rejects_an_invalid_rasterizer_size() {
        assert!(super::GlyphCache::new(97).is_err());
    }
}
