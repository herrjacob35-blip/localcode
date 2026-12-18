// SPDX-License-Identifier: Apache-2.0
//! Small axis-aligned layout primitives.

use crate::gfx::geometry::{Rect, Size};

/// Padding on all four sides.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Insets {
    pub top: u32,
    pub right: u32,
    pub bottom: u32,
    pub left: u32,
}

impl Insets {
    pub const fn all(value: u32) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }
    pub const fn symmetric(horizontal: u32, vertical: u32) -> Self {
        Self {
            top: vertical,
            right: horizontal,
            bottom: vertical,
            left: horizontal,
        }
    }
}

/// Layout axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

/// Constraints passed to child layout.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Constraints {
    pub min_width: u32,
    pub max_width: u32,
    pub min_height: u32,
    pub max_height: u32,
}

impl Constraints {
    pub fn from_size(size: Size) -> Self {
        Self {
            min_width: 0,
            max_width: size.width,
            min_height: 0,
            max_height: size.height,
        }
    }
    pub fn contains(self, size: Size) -> bool {
        size.width >= self.min_width
            && size.width <= self.max_width
            && size.height >= self.min_height
            && size.height <= self.max_height
    }
}

/// Divides a bounds rectangle along an axis.
pub fn split(rect: Rect, axis: Axis, first: u32) -> (Rect, Rect) {
    match axis {
        Axis::Horizontal => {
            let split = first.min(rect.width);
            (
                Rect::new(rect.x, rect.y, split, rect.height),
                Rect::new(
                    rect.x.saturating_add(split as i32),
                    rect.y,
                    rect.width - split,
                    rect.height,
                ),
            )
        }
        Axis::Vertical => {
            let split = first.min(rect.height);
            (
                Rect::new(rect.x, rect.y, rect.width, split),
                Rect::new(
                    rect.x,
                    rect.y.saturating_add(split as i32),
                    rect.width,
                    rect.height - split,
                ),
            )
        }
    }
}

/// Insets a rectangle by bounded padding.
pub fn inset(rect: Rect, insets: Insets) -> Rect {
    let horizontal = insets.left.saturating_add(insets.right).min(rect.width);
    let vertical = insets.top.saturating_add(insets.bottom).min(rect.height);
    Rect::new(
        rect.x.saturating_add(insets.left as i32),
        rect.y.saturating_add(insets.top as i32),
        rect.width - horizontal,
        rect.height - vertical,
    )
}
