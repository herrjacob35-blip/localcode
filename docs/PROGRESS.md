# Progress

## Phase 0 — Skeleton

- **Works:** dependency-free Cargo package; complete planned file tree; crate
  module declarations; startup error type, argument parsing, platform directory
  resolution, local size-rotated log, help/version output, SPDX and dependency
  audit integration test; initial project and CI documentation.
- **Stubbed:** GUI rendering, font, editor, filesystem editing, syntax,
  JSON/networking, AI, diff, git, and LSP behavior.

## Phase 1 — Platform foundation

- **Works:** platform-neutral window/event interface; local X11 socket setup
  and authorization; Linux native window creation, resize/close/key/button/
  pointer events, bounded UTF-8 clipboard selection, and screen-DPI estimate;
  Win32 window creation, message pumping, keyboard/mouse/text/resize/close
  events, Unicode clipboard, and per-window DPI query. Startup now opens a
  native window and blocks for events instead of exiting.
- **Stubbed:** X11 keycodes are not translated to symbols/text; cursor-shape
  changes, XRandR monitor/DPI changes, clipboard payloads above 16 KiB, and
  runtime validation on Windows remain outstanding. The new window is blank
  until the graphics and UI phases.
- **Next:** Phase 2 framebuffer, painter, clipping, damage tracking, and native
  presentation.

This is still not a usable code editor or release-quality beta.
