// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Apache-2.0
//! Dependency-free native widget gallery.

use std::time::Duration;

use localcode::font::Rasterizer;
use localcode::gfx::color::Color;
use localcode::gfx::framebuffer::Framebuffer;
use localcode::gfx::geometry::{Point, Rect};
use localcode::gfx::painter::Painter;
use localcode::platform::{open_window, PlatformEvent, WindowConfig};

fn draw_text(framebuffer: &mut Framebuffer, text: &str, x: i32, y: i32) {
    if let Ok(rasterizer) = Rasterizer::new(16) {
        let mut x = x;
        for character in text.chars() {
            if let Ok(glyph) = rasterizer.rasterize(character) {
                rasterizer.draw(
                    framebuffer,
                    Point { x, y },
                    &glyph,
                    Color::rgb(220, 224, 232),
                );
                x = x.saturating_add(i32::try_from(glyph.advance).unwrap_or(12));
            }
        }
    }
}

fn main() -> Result<(), localcode::error::Error> {
    let mut window = open_window(WindowConfig {
        title: "localcode widget gallery".to_owned(),
        width: 720,
        height: 480,
    })?;
    let (width, height) = window.size();
    let mut framebuffer = Framebuffer::new(width, height)?;

    loop {
        let (width, height) = window.size();
        {
            let mut painter = Painter::new(&mut framebuffer);
            painter.clear(Color::rgb(24, 26, 31));
            painter.fill_rect(Rect::new(24, 24, 160, 32), Color::rgb(92, 150, 220));
            painter.fill_rect(Rect::new(24, 72, 320, 32), Color::rgb(38, 42, 49));
            painter.fill_rect(Rect::new(24, 120, 180, 28), Color::rgb(38, 42, 49));
            painter.fill_rect(Rect::new(24, 164, 420, 180), Color::rgb(38, 42, 49));
            painter.fill_rect(
                Rect::new(
                    0,
                    i32::try_from(height.saturating_sub(24)).unwrap_or(0),
                    width,
                    24,
                ),
                Color::rgb(38, 42, 49),
            );
        }
        draw_text(&mut framebuffer, "Widget Gallery", 24, 8);
        draw_text(&mut framebuffer, "Button", 36, 80);
        draw_text(&mut framebuffer, "Text input", 36, 128);
        draw_text(&mut framebuffer, "Text area", 36, 172);
        draw_text(&mut framebuffer, "Status bar", 12, height as i32 - 20);

        window.present(&framebuffer, &[Rect::new(0, 0, width, height)])?;
        match window.poll_event(Duration::from_secs(60))? {
            Some(PlatformEvent::CloseRequested) => break,
            Some(PlatformEvent::Resized { width, height }) => {
                framebuffer.resize(width, height)?;
            }
            _ => {}
        }
    }
    Ok(())
}
