// SPDX-License-Identifier: Apache-2.0
//! Replacement glyph for unsupported characters.

use super::glyph::Pattern7;

/// Returns the original boxed replacement pattern.
pub const fn pattern() -> Pattern7 {
    Pattern7::new([31, 17, 17, 17, 17, 17, 31])
}
