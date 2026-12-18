// SPDX-License-Identifier: Apache-2.0
//! Application startup and top-level command dispatch.

use crate::cli::{self, Request};
use crate::error::Result;
use crate::gfx::color::Color;
use crate::gfx::damage::Damage;
use crate::gfx::framebuffer::Framebuffer;
use crate::gfx::geometry::Rect;
use crate::gfx::painter::Painter;
use crate::logging;
use crate::paths::DirectorySet;
use crate::platform::{self, PlatformEvent, WindowConfig};
use std::time::Duration;

/// Parses startup arguments and dispatches the supported startup request.
pub fn run() -> Result<()> {
    match cli::parse(std::env::args_os().skip(1))? {
        Request::Help => {
            println!("{}", cli::HELP);
        }
        Request::Version => {
            println!("localcode {}", crate::version::VERSION);
        }
        Request::Launch(options) => {
            let directories = DirectorySet::resolve(options.config_dir)?;
            logging::init(&directories.state)?;
            logging::log("INFO", "localcode startup")?;
            if options.safe_mode {
                println!("localcode safe mode is enabled");
            }
            let mut window = platform::open_window(WindowConfig::default())?;
            let (width, height) = window.size();
            let mut framebuffer = Framebuffer::new(width, height)?;
            let mut damage = Damage::new(width, height);
            damage.mark_full();
            draw_canvas(&mut framebuffer);
            window.present(&framebuffer, &damage.take())?;
            if let Some(path) = options.project {
                logging::log(
                    "INFO",
                    &format!("project path supplied: {}", path.display()),
                )?;
            }
            loop {
                match window.poll_event(Duration::from_secs(60))? {
                    Some(PlatformEvent::CloseRequested) => break,
                    Some(PlatformEvent::RedrawRequested) => {
                        damage.mark_full();
                        window.present(&framebuffer, &damage.take())?;
                    }
                    Some(PlatformEvent::Resized { width, height }) => {
                        framebuffer.resize(width, height)?;
                        damage.resize(width, height);
                        draw_canvas(&mut framebuffer);
                        window.present(&framebuffer, &damage.take())?;
                    }
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn draw_canvas(framebuffer: &mut Framebuffer) {
    let (width, height) = framebuffer.size();
    let mut painter = Painter::new(framebuffer);
    painter.clear(Color::rgb(30, 32, 36));
    painter.fill_rect(Rect::new(0, 0, width, 1), Color::rgb(52, 56, 64));
    painter.fill_rect(Rect::new(0, 0, 1, height), Color::rgb(52, 56, 64));
}
