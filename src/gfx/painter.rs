// SPDX-License-Identifier: Apache-2.0
//! Clipped software drawing operations.

use super::color::Color;
use super::framebuffer::Framebuffer;
use super::geometry::Rect;

/// Draws into a framebuffer subject to a rectangular clip.
pub struct Painter<'a> {
    framebuffer: &'a mut Framebuffer,
    clip: Rect,
}

impl<'a> Painter<'a> {
    /// Creates a painter clipped to the complete framebuffer.
    pub fn new(framebuffer: &'a mut Framebuffer) -> Self {
        let (width, height) = framebuffer.size();
        Self {
            framebuffer,
            clip: Rect::new(0, 0, width, height),
        }
    }

    /// Replaces the current clip with its intersection with the framebuffer.
    pub fn set_clip(&mut self, clip: Rect) {
        let (width, height) = self.framebuffer.size();
        self.clip = clip
            .intersection(Rect::new(0, 0, width, height))
            .unwrap_or_default();
    }

    /// Returns the current clip rectangle.
    pub const fn clip(&self) -> Rect {
        self.clip
    }

    /// Clears all pixels, independent of the current clip.
    pub fn clear(&mut self, color: Color) {
        self.framebuffer.pixels_mut().fill(color);
    }

    /// Fills a rectangle, blending partially transparent colors over pixels.
    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        let Some(clipped) = rect.intersection(self.clip) else {
            return;
        };
        for y in clipped.y as u32..(clipped.y as u32 + clipped.height) {
            let row = y as usize * self.framebuffer.size().0 as usize;
            for x in clipped.x as u32..(clipped.x as u32 + clipped.width) {
                let pixel = &mut self.framebuffer.pixels_mut()[row + x as usize];
                *pixel = if color.a == 255 {
                    color
                } else {
                    color.over(*pixel)
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn drawing_respects_clip_and_blends_alpha() {
        use crate::gfx::color::Color;
        use crate::gfx::framebuffer::Framebuffer;
        use crate::gfx::geometry::Rect;

        let mut framebuffer = Framebuffer::new(4, 3).expect("framebuffer");
        let mut painter = super::Painter::new(&mut framebuffer);
        painter.clear(Color::rgb(10, 20, 30));
        painter.set_clip(Rect::new(1, 1, 2, 1));
        painter.fill_rect(Rect::new(0, 0, 4, 3), Color::rgba(255, 0, 0, 128));
        assert_eq!(
            painter.framebuffer.pixel(0, 1),
            Some(Color::rgb(10, 20, 30))
        );
        assert_eq!(
            painter.framebuffer.pixel(1, 1),
            Some(Color::rgb(133, 10, 15))
        );
    }
}
