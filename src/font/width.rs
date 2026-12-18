// SPDX-License-Identifier: Apache-2.0
//! Display-width and tab helpers for the original font.

/// Maximum display width returned for a Unicode scalar.
pub const MAX_DISPLAY_WIDTH: u32 = 2;

/// Returns a simple terminal-style display width.
///
/// The implementation deliberately omits shaping and grapheme clustering:
/// combining marks are zero, CJK ranges and fullwidth characters are two,
/// tabs are a caller-supplied advance width.
pub fn char_width(character: char) -> u32 {
    if character == '\0' || is_combining(character) {
        0
    } else if character as u32 >= 0x1100
        && (character as u32 <= 0x115f
            || character as u32 >= 0x2e80 && character as u32 <= 0x303e
            || character as u32 >= 0x3040 && character as u32 <= 0xa4cf
            || character as u32 >= 0xac00 && character as u32 <= 0xd7a3
            || character as u32 >= 0xf900 && character as u32 <= 0xfaff
            || character as u32 >= 0xfe10 && character as u32 <= 0xfe19
            || character as u32 >= 0xfe30 && character as u32 <= 0xfe6f
            || character as u32 >= 0xff00 && character as u32 <= 0xff60
            || character as u32 >= 0xffe0 && character as u32 <= 0xffe6)
    {
        2
    } else {
        1
    }
}

/// Returns the next tab stop for a zero-based column and tab width.
pub fn next_tab_stop(column: u32, tab_width: u32) -> u32 {
    let tab_width = tab_width.max(1);
    ((column / tab_width) + 1) * tab_width
}

fn is_combining(character: char) -> bool {
    let value = character as u32;
    matches!(value,
        0x0300..=0x036f
        | 0x1ab0..=0x1aff
        | 0x1dc0..=0x1dff
        | 0x20d0..=0x20ff
        | 0xfe00..=0xfe0f
        | 0xfe20..=0xfe2f
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn computes_simple_display_width_and_tab_stops() {
        assert_eq!(super::char_width('A'), 1);
        assert_eq!(super::char_width('\u{0301}'), 0);
        assert_eq!(super::char_width('\u{754c}'), 2);
        assert_eq!(super::next_tab_stop(3, 4), 4);
        assert_eq!(super::next_tab_stop(8, 4), 12);
    }
}
