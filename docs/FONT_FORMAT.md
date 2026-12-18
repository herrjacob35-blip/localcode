# Font Format

# Original Bitmap Font Format

localcode uses an original, first-party bitmap font. No font files or third-party
glyph tables are bundled.

## Source format

- ASCII and selected Latin-1/symbol characters are defined by `src/font/`.
- Glyph source patterns are seven rows of five bits.
- `Pattern7::pixel(x,y)` returns the occupied state for source coordinates.
- Unsupported Unicode scalars rasterize to a boxed replacement glyph.
- The font intentionally has limited Unicode coverage and no shaping.

## Rasterization

`Rasterizer` accepts sizes from 8 through 96 pixels. It scales source patterns
with nearest-neighbor sampling independently in x and y. Metrics are derived
from the requested size; glyph advance, ascent, descent, and line height are
reported by `FontMetrics`.

`GlyphCache` retains at most 4096 `(character,size)` entries. Cache lookup moves
the matching entry to the front, which bounds both memory and repeated lookup
work.

## Display width

`char_width` implements a small terminal-style width policy:

- combining marks use width zero;
- CJK/fullwidth ranges use width two;
- other characters use width one;
- tabs advance to the next caller-defined tab stop.

This is not grapheme segmentation or complex text shaping.
