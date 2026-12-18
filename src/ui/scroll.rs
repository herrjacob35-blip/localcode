// SPDX-License-Identifier: Apache-2.0
//! Scroll offsets and bounded viewport logic.

/// A scroll state with a viewport and content extent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scroll {
    pub offset: u32,
    pub viewport: u32,
    pub extent: u32,
}

impl Scroll {
    pub const fn new(viewport: u32, extent: u32) -> Self {
        Self {
            offset: 0,
            viewport,
            extent,
        }
    }
    pub fn set_extent(&mut self, extent: u32) {
        self.extent = extent;
        self.clamp();
    }
    pub fn set_viewport(&mut self, viewport: u32) {
        self.viewport = viewport;
        self.clamp();
    }
    pub fn scroll_to(&mut self, offset: u32) {
        self.offset = offset;
        self.clamp();
    }
    pub fn scroll_by(&mut self, delta: i32) {
        if delta < 0 {
            self.offset = self.offset.saturating_sub(delta.unsigned_abs());
        } else {
            self.offset = self.offset.saturating_add(delta as u32);
        }
        self.clamp();
    }
    fn max_offset(self) -> u32 {
        self.extent.saturating_sub(self.viewport)
    }
    fn clamp(&mut self) {
        self.offset = self.offset.min(self.max_offset());
    }
}

impl Default for Scroll {
    fn default() -> Self {
        Self::new(0, 0)
    }
}
