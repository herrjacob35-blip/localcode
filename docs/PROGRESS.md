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
  runtime validation on Windows remain outstanding.

## Phase 2 — Graphics

- **Works:** bounded RGBA framebuffer with checked allocation and resize;
  clipped painter, straight-alpha compositing, image blitting, and damage
  tracking with coalescing and a fragmentation cap. Linux presents dirty
  rectangles using the X11 root TrueColor format and bounded PutImage strips;
  Windows uses top-down 32-bit GDI DIB transfers. Startup now draws a simple
  canvas and repaints after resize or expose.
- **Stubbed:** font rasterization, text drawing, icons, and widgets are future
  phases. X11 presentation currently supports TrueColor visuals and common
  16/24/32-bit pixel formats; Windows has been cross-compiled but not runtime
  tested. No rendering performance measurements have been recorded.
- **Next:** Phase 3 original font data, rasterizer, glyph cache, and display
  width handling.

## Phase 3 — Original font

- **Works:** original 5x7 ASCII bitmap patterns for every ASCII scalar,
  selected Latin-1 and box-drawing/arrows, replacement fallback glyph,
  nearest-neighbor rasterization at 8–96 pixels, font metrics, tab/combining/
  wide-character display-width helpers, bounded 4096-entry glyph cache, and
  startup text rendering of the "localcode" title.
- **Stubbed:** complex text shaping, ligatures, grapheme clusters, right-to-left
  layout, international keyboard input, and the complete Unicode font remain
  outside the 0.0.1 font implementation.
- **Next:** Phase 5 editor core.

## Phase 4 — UI toolkit

- **Works:** Widget and UiEvent contracts, hit testing, inset/split/constraints
  layout, three semantic themes, keyboard focus cycling, bounded scrolling and
  thumb layout, labels, buttons, checkboxes, text inputs and text areas,
  dropdowns, lists, tabs, split panes, trees, menus, context menus, menubars,
  toolbars, status bars, tooltips, notifications, progress, dialogs, file
  dialogs, find bars, command palette, settings view, animation state, and a
  native widget gallery example. Startup renders a themed button, checkbox,
  text input, title bar, and status bar and accepts Tab, text, button, and
  checkbox keyboard/mouse events.
- **Stubbed:** widgets do not yet have the full editor interaction model,
  native accessibility, drag-and-drop, or all advanced rendering states.
  Keyboard text input depends on the platform UTF-16 path and X11 keymap
  translation remains incomplete.
- **Next:** Phase 5 buffer, line index, cursors, selections, history, search,
  replace, keymap, indentation, brackets, comments, folding, view, and gutter.

This is still not a usable code editor or release-quality beta.
