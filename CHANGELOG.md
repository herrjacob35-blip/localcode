# Changelog

## 0.0.1-beta - 2026-12-18

- Created the Phase 0 Rust project and the planned module/file layout.
- Added crate-wide startup errors, command-line parsing, platform paths, and
  local file logging.
- Added an SPDX/dependency audit test and initial CI/documentation.
- Added the initial native platform layer: Linux/X11 and Win32 windows,
  event/message pumping, resize/input/close events, DPI scale, and plain-text
  clipboard support.
- Added a bounded RGBA framebuffer, clipped software painter, alpha compositing,
  image blitting, and coalescing dirty-region tracking.
- Added native damage presentation using X11 ZPixmap/PutImage and Win32 GDI,
  including a rendered canvas on startup and redraw after resize/expose.
- Graphics, editing, and local AI features remain unimplemented.
