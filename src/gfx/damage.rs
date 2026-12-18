// SPDX-License-Identifier: Apache-2.0
//! Bounded dirty-rectangle tracking for redraws.

use super::geometry::Rect;

/// Maximum number of independent rectangles before damage becomes full-surface.
const MAX_RECTS: usize = 64;

/// Tracks pixel regions that need to be presented.
#[derive(Debug, Clone)]
pub struct Damage {
    bounds: Rect,
    rects: Vec<Rect>,
    full: bool,
}

impl Damage {
    /// Creates a tracker bounded to the drawable surface.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            bounds: Rect::new(0, 0, width, height),
            rects: Vec::new(),
            full: false,
        }
    }

    /// Updates the drawable bounds and marks the full surface dirty.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.bounds = Rect::new(0, 0, width, height);
        self.mark_full();
    }

    /// Marks a clipped rectangle dirty, merging adjacent or overlapping regions.
    pub fn mark(&mut self, rect: Rect) {
        let Some(mut merged) = rect.intersection(self.bounds) else {
            return;
        };
        if self.full {
            return;
        }
        let mut index = 0;
        while index < self.rects.len() {
            if merged.touches(self.rects[index]) {
                let Some(union) = merged.union(self.rects.remove(index)) else {
                    self.mark_full();
                    return;
                };
                merged = union;
                index = 0;
            } else {
                index += 1;
            }
        }
        self.rects.push(merged);
        if self.rects.len() > MAX_RECTS {
            self.mark_full();
        }
    }

    /// Marks all pixels dirty.
    pub fn mark_full(&mut self) {
        self.full = true;
        self.rects.clear();
    }

    /// Returns whether any pixels need presentation.
    pub fn is_empty(&self) -> bool {
        !self.full && self.rects.is_empty()
    }

    /// Takes the dirty regions, returning one full-bounds rectangle when needed.
    pub fn take(&mut self) -> Vec<Rect> {
        if self.full {
            self.full = false;
            if self.bounds.is_empty() {
                return Vec::new();
            }
            return vec![self.bounds];
        }
        std::mem::take(&mut self.rects)
    }
}

impl Default for Damage {
    fn default() -> Self {
        Self::new(0, 0)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn clips_merges_and_clears_dirty_regions() {
        let mut damage = super::Damage::new(10, 10);
        damage.mark(super::Rect::new(-2, 1, 5, 3));
        damage.mark(super::Rect::new(3, 1, 2, 3));
        assert_eq!(damage.take(), vec![super::Rect::new(0, 1, 5, 3)]);
        assert!(damage.is_empty());
    }

    #[test]
    fn excessive_fragmentation_collapses_to_full_damage() {
        let mut damage = super::Damage::new(200, 200);
        for index in 0..65 {
            damage.mark(super::Rect::new(index * 3, 0, 1, 1));
        }
        assert_eq!(damage.take(), vec![super::Rect::new(0, 0, 200, 200)]);
    }
}
