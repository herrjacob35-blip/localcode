// SPDX-License-Identifier: Apache-2.0
//! Clipped image-to-framebuffer compositing.

use super::framebuffer::Framebuffer;
use super::geometry::{Point, Rect};
use super::image::Image;

/// Composites an image at `destination`, returning the pixels actually changed.
pub fn blit(
    image: &Image,
    framebuffer: &mut Framebuffer,
    destination: Point,
    clip: Rect,
) -> Option<Rect> {
    let (source_width, source_height) = image.size();
    let source_bounds = Rect::new(destination.x, destination.y, source_width, source_height);
    let (target_width, target_height) = framebuffer.size();
    let target_bounds = Rect::new(0, 0, target_width, target_height);
    let visible = source_bounds
        .intersection(target_bounds)?
        .intersection(clip)?;
    for y in visible.y as u32..(visible.y as u32 + visible.height) {
        let source_y = (y as i64 - i64::from(destination.y)) as usize;
        let target_row = y as usize * target_width as usize;
        let source_row = source_y * source_width as usize;
        for x in visible.x as u32..(visible.x as u32 + visible.width) {
            let source_x = (x as i64 - i64::from(destination.x)) as usize;
            let color = image.pixels()[source_row + source_x];
            let target = &mut framebuffer.pixels_mut()[target_row + x as usize];
            *target = if color.a == 255 {
                color
            } else {
                color.over(*target)
            };
        }
    }
    Some(visible)
}

#[cfg(test)]
mod tests {
    #[test]
    fn blit_clips_destination_and_composites_alpha() {
        use crate::gfx::color::Color;
        use crate::gfx::framebuffer::Framebuffer;
        use crate::gfx::geometry::{Point, Rect};
        use crate::gfx::image::Image;

        let source =
            Image::new(2, 1, vec![Color::WHITE, Color::rgba(255, 0, 0, 128)]).expect("image");
        let mut target = Framebuffer::new(2, 1).expect("framebuffer");
        target.pixels_mut().fill(Color::BLACK);
        assert_eq!(
            super::blit(
                &source,
                &mut target,
                Point { x: -1, y: 0 },
                Rect::new(0, 0, 2, 1)
            ),
            Some(Rect::new(0, 0, 1, 1))
        );
        assert_eq!(
            target.pixel(0, 0),
            Some(Color::rgba(255, 0, 0, 128).over(Color::BLACK))
        );
        assert_eq!(target.pixel(1, 0), Some(Color::BLACK));
    }
}
