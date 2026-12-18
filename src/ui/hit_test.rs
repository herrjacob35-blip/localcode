// SPDX-License-Identifier: Apache-2.0
//! Point hit testing.

use crate::gfx::geometry::Rect;

/// Returns whether a point is inside a rectangle.
pub fn contains(rect: Rect, x: i32, y: i32) -> bool {
    if rect.is_empty() {
        false
    } else {
        let right = i64::from(rect.x).saturating_add(i64::from(rect.width));
        let bottom = i64::from(rect.y).saturating_add(i64::from(rect.height));
        i64::from(x) >= i64::from(rect.x)
            && i64::from(x) < right
            && i64::from(y) >= i64::from(rect.y)
            && i64::from(y) < bottom
    }
}
