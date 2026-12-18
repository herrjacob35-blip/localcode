// SPDX-License-Identifier: Apache-2.0
//! Application startup and top-level command dispatch.

use crate::cli::{self, Request};
use crate::error::Result;
use crate::font::Rasterizer;
use crate::gfx::color::Color;
use crate::gfx::damage::Damage;
use crate::gfx::framebuffer::Framebuffer;
use crate::gfx::geometry::Rect;
use crate::gfx::painter::Painter;
use crate::logging;
use crate::paths::DirectorySet;
use crate::platform::{self, PlatformEvent, WindowConfig};
use crate::ui::button::Button;
use crate::ui::checkbox::Checkbox;
use crate::ui::focus::FocusManager;
use crate::ui::text_input::TextInput;
use crate::ui::theme::Theme;
use crate::ui::widget::{UiEvent, Widget};
use std::time::Duration;

struct UiState {
    theme: Theme,
    button: Button,
    checkbox: Checkbox,
    input: TextInput,
    focus: FocusManager,
}

impl UiState {
    fn new(width: u32, height: u32) -> Self {
        let bounds = crate::gfx::geometry::Rect::new(24, 72, 180, 32);
        let checkbox_bounds = crate::gfx::geometry::Rect::new(24, 120, 180, 28);
        let input_bounds = crate::gfx::geometry::Rect::new(24, 164, 320, 32);
        let button = Button::new(1, "Open", bounds);
        let checkbox = Checkbox::new(2, "Word wrap", checkbox_bounds);
        let input = TextInput::new(3, input_bounds, 256);
        let mut focus = FocusManager::new(vec![1, 2, 3]);
        focus.set(1);
        let _ = width;
        let _ = height;
        Self {
            theme: Theme::dark(),
            button,
            checkbox,
            input,
            focus,
        }
    }
    fn resize(&mut self, width: u32, height: u32) {
        self.button
            .set_bounds(crate::gfx::geometry::Rect::new(24, 72, width.min(180), 32));
        self.checkbox
            .set_bounds(crate::gfx::geometry::Rect::new(24, 120, width.min(180), 28));
        self.input.set_bounds(crate::gfx::geometry::Rect::new(
            24,
            164,
            width.saturating_sub(48).min(320),
            32,
        ));
        let _ = height;
    }
    fn handle(&mut self, event: UiEvent) -> bool {
        if let UiEvent::Key {
            pressed: true,
            code: 9,
            ..
        } = event
        {
            self.focus.next();
            return true;
        }
        match self.focus.focused() {
            Some(1) => self.button.handle_event(event),
            Some(2) => self.checkbox.handle_event(event),
            Some(3) => self.input.handle_event(event),
            _ => false,
        }
    }
}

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
            let mut ui = UiState::new(width, height);
            damage.mark_full();
            draw_canvas(&mut framebuffer, &ui);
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
                        draw_canvas(&mut framebuffer, &ui);
                        window.present(&framebuffer, &damage.take())?;
                    }
                    Some(PlatformEvent::Resized { width, height }) => {
                        framebuffer.resize(width, height)?;
                        damage.resize(width, height);
                        ui.resize(width, height);
                        draw_canvas(&mut framebuffer, &ui);
                        window.present(&framebuffer, &damage.take())?;
                    }
                    Some(event) => {
                        if let Some(ui_event) = Option::<UiEvent>::from(event) {
                            if ui.handle(ui_event) {
                                damage.mark_full();
                                draw_canvas(&mut framebuffer, &ui);
                                window.present(&framebuffer, &damage.take())?;
                            }
                        }
                    }
                    None => {}
                }
            }
        }
    }
    Ok(())
}

fn draw_canvas(framebuffer: &mut Framebuffer, ui: &UiState) {
    let (width, height) = framebuffer.size();
    {
        let mut painter = Painter::new(framebuffer);
        painter.clear(ui.theme.background);
        painter.fill_rect(Rect::new(0, 0, width, 32), ui.theme.surface);
        painter.fill_rect(Rect::new(0, 32, width, 1), ui.theme.border);
        painter.fill_rect(
            ui.button.bounds,
            if ui.button.hovered {
                ui.theme.surface_hover
            } else {
                ui.theme.accent
            },
        );
        painter.fill_rect(ui.checkbox.bounds, ui.theme.surface);
        painter.fill_rect(ui.input.bounds, ui.theme.surface);
        let checkbox_mark = Rect::new(ui.checkbox.bounds.x + 6, ui.checkbox.bounds.y + 6, 16, 16);
        painter.fill_rect(
            checkbox_mark,
            if ui.checkbox.checked {
                ui.theme.accent
            } else {
                ui.theme.border
            },
        );
        let status = Rect::new(
            0,
            i32::try_from(height.saturating_sub(24)).unwrap_or(0),
            width,
            24,
        );
        painter.fill_rect(status, ui.theme.surface);
        painter.fill_rect(
            Rect::new(
                0,
                i32::try_from(height.saturating_sub(24)).unwrap_or(0),
                width,
                1,
            ),
            ui.theme.border,
        );
    }
    draw_text(framebuffer, "localcode", 18, 8, 16, ui.theme.text);
    draw_text(
        framebuffer,
        &ui.button.label,
        ui.button.bounds.x + 12,
        ui.button.bounds.y + 8,
        16,
        ui.theme.text,
    );
    draw_text(
        framebuffer,
        &ui.checkbox.label,
        ui.checkbox.bounds.x + 30,
        ui.checkbox.bounds.y + 6,
        16,
        ui.theme.text,
    );
    draw_text(
        framebuffer,
        &ui.input.text,
        ui.input.bounds.x + 8,
        ui.input.bounds.y + 8,
        16,
        ui.theme.text,
    );
    draw_text(
        framebuffer,
        "Ln 1, Col 1  UTF-8  LF  local model",
        12,
        height as i32 - 20,
        16,
        ui.theme.muted,
    );
}

fn draw_text(
    framebuffer: &mut Framebuffer,
    text: &str,
    mut x: i32,
    y: i32,
    size: u32,
    color: Color,
) {
    if let Ok(rasterizer) = Rasterizer::new(size) {
        for character in text.chars() {
            if let Ok(glyph) = rasterizer.rasterize(character) {
                rasterizer.draw(
                    framebuffer,
                    crate::gfx::geometry::Point { x, y },
                    &glyph,
                    color,
                );
                x = x.saturating_add(i32::try_from(glyph.advance).unwrap_or(12));
            }
        }
    }
}
