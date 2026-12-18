// SPDX-License-Identifier: Apache-2.0
//! Cursor shapes requested by widgets and translated by platform backends.

/// Semantic cursor shape independent of operating-system constants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorIcon {
    /// Standard arrow cursor.
    Default,
    /// Text insertion cursor.
    Text,
    /// Hand pointer for clickable content.
    Hand,
    /// Horizontal resize cursor.
    ResizeHorizontal,
    /// Vertical resize cursor.
    ResizeVertical,
}

#[cfg(test)]
mod tests {
    use super::CursorIcon;

    #[test]
    fn cursor_variants_are_distinct() {
        assert_ne!(CursorIcon::Default, CursorIcon::Text);
    }
}
