// SPDX-License-Identifier: Apache-2.0
//! Application startup and top-level command dispatch.

use crate::cli::{self, Request};
use crate::editor::cursor::Cursor;
use crate::editor::history::{Edit, History};
use crate::editor::line_index::LineIndex;
use crate::editor::view::View;
use crate::editor::Buffer;
use crate::error::Result;
use crate::font::Rasterizer;
use crate::fs::project::Project;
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
    buffer: Buffer,
    cursor: Cursor,
    history: History,
    line_index: LineIndex,
    view: View,
    project: Option<Project>,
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
        let buffer = Buffer::new("").unwrap_or_default();
        let line_index = LineIndex::rebuild(buffer.text());
        Self {
            theme: Theme::dark(),
            button,
            checkbox,
            input,
            focus,
            buffer,
            cursor: Cursor::new(0),
            history: History::default(),
            line_index,
            view: View::new(30),
            project: None,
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
        self.view.visible_lines = height.saturating_sub(220).max(1) as usize / 16;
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
        if let UiEvent::Text { code_unit } = event {
            if self.focus.focused() == Some(3) {
                if let Some(character) = char::from_u32(u32::from(code_unit)) {
                    if !character.is_control() {
                        let text = character.to_string();
                        if let Ok(end) = self.buffer.insert(self.cursor.offset, &text) {
                            self.history.record(Edit {
                                start: self.cursor.offset,
                                inserted: text,
                                removed: String::new(),
                            });
                            self.cursor.offset = end;
                            self.line_index = LineIndex::rebuild(self.buffer.text());
                            self.input.set_text(self.buffer.text());
                            return true;
                        }
                    }
                }
            }
        }
        if let UiEvent::Key {
            pressed: true,
            code,
            ..
        } = event
        {
            if self.focus.focused() == Some(3) {
                match code {
                    8 => {
                        if self.cursor.offset > 0 {
                            let start = self.buffer.text()[..self.cursor.offset]
                                .char_indices()
                                .next_back()
                                .map_or(0, |(index, _)| index);
                            if let Ok(removed) = self.buffer.delete(start, self.cursor.offset) {
                                self.history.record(Edit {
                                    start,
                                    inserted: String::new(),
                                    removed,
                                });
                                self.cursor.offset = start;
                                self.line_index = LineIndex::rebuild(self.buffer.text());
                                self.input.set_text(self.buffer.text());
                                return true;
                            }
                        }
                    }
                    37 => {
                        self.cursor.offset = self.cursor.offset.saturating_sub(1);
                        self.cursor.offset = self.buffer.clamp_offset(self.cursor.offset);
                        return true;
                    }
                    39 => {
                        self.cursor.offset = (self.cursor.offset + 1).min(self.buffer.len());
                        self.cursor.offset = self.buffer.clamp_offset(self.cursor.offset);
                        return true;
                    }
                    122 => {
                        if let Ok(undid) = self.history.undo(&mut self.buffer) {
                            if undid {
                                self.line_index = LineIndex::rebuild(self.buffer.text());
                                self.input.set_text(self.buffer.text());
                                self.cursor.offset = self.cursor.offset.min(self.buffer.len());
                                return true;
                            }
                        }
                    }
                    121 => {
                        if let Ok(redid) = self.history.redo(&mut self.buffer) {
                            if redid {
                                self.line_index = LineIndex::rebuild(self.buffer.text());
                                self.input.set_text(self.buffer.text());
                                self.cursor.offset = self.cursor.offset.min(self.buffer.len());
                                return true;
                            }
                        }
                    }
                    _ => {}
                }
            }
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
            crate::panic_hook::install(&directories.state);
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
                match Project::open(&path) {
                    Ok(project) => {
                        ui.project = Some(project);
                        damage.mark_full();
                        draw_canvas(&mut framebuffer, &ui);
                        window.present(&framebuffer, &damage.take())?;
                    }
                    Err(error) => {
                        logging::log("ERROR", &format!("could not open project: {error}"))?;
                    }
                }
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
        ui.buffer.text(),
        ui.input.bounds.x + 8,
        ui.input.bounds.y + 8,
        16,
        ui.theme.text,
    );
    let (line, column) = ui.line_index.line_col(ui.cursor.offset);
    let status = format!(
        "Ln {}, Col {}  UTF-8  LF  {}{}",
        line + 1,
        column + 1,
        if ui.history.undo_len() > 0 {
            "Modified"
        } else {
            "Ready"
        },
        ui.project
            .as_ref()
            .map(|project| format!("  {}", project.root.display()))
            .unwrap_or_default()
    );
    draw_text(
        framebuffer,
        &status,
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
