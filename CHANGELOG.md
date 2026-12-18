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
- Added the original bitmap font: five-by-seven ASCII patterns, selected
  Latin-1 and box-drawing glyphs, nearest-neighbor scaling, metrics, fallback
  glyph, display-width helpers, and a 4096-entry glyph cache.
- Startup now draws the "localcode" title with the original bitmap font.
- Added the Phase 4 toolkit foundations: Widget contract, hit testing,
  constraints and inset/split layout, dark/light/high-contrast themes,
  cyclic focus, bounded scroll/scrollbar state, text/button/checkbox controls,
  lists/tabs/dropdowns/trees/splits, menus/toolbars/status bars, dialogs,
  notifications, find/command palette/settings states, and a native gallery
  example.
- Added the Phase 5 editor core: bounded UTF-8 buffer, maintained line index,
  cursors and selections, 64-cursor limit, grouped undo/redo history, plain
  search and replace, indentation, bracket matching, comment toggles,
  indentation folds, gutter widths, encoding and line-ending detection,
  word navigation, whitespace cleanup, keymap actions, large-file thresholds,
  and visible-line viewport state.
- Added Phase 6 filesystem foundations: project-root opening and canonical
  validation, project-jail path normalization, iterative bounded directory
  walking, glob and .gitignore-style matching, atomic same-directory writes,
  read-only/full-disk error paths, recovery snapshots, polling change detection,
  recent projects, permissions, and bounded find-in-files.
- Added Phase 7 syntax highlighting: extension/shebang language detection,
  per-line lexer state, incremental re-highlight storage, and lexers for Rust,
  Python, C/C++, JSON, TOML, YAML, Shell, Markdown, and plain text.
- Added Phase 8 JSON/networking: bounded JSON values/parser/writer/pointer,
  loopback-only host policy, HTTP URL parsing, HTTP/1.1 requests and bounded
  responses, chunked transfer decoding, NDJSON/SSE parsing, and a local mock
  Ollama/OpenAI-compatible server example.
- Added Phase 9 AI foundations: LocalBackend trait, Ollama and llama.cpp
  model/chat operations, context assembly and preview, prompt templates and
  actions, cancellation tokens, approximate budgeting, untrusted delimiters,
  local chat-history save/delete, inline-completion debounce state, and AI
  panel state.
- Added Phase 10 diff and VCS: bounded Myers-style line diff, intra-line
  character diff, pending/accepted/rejected hunks, unified/side-by-side diff
  view state, fixed-argument read-only git status/diff, and per-line gutter
  markers.
- Added Phase 11 optional LSP: JSON-RPC 2.0 request/notification encoding,
  Content-Length stdio transport, bounded child-server startup, capability
  negotiation, diagnostics, hover, definition, and completion requests.
- Added Phase 12 hardening: panic crash reports in the state directory,
  safe-mode settings, bounded config parsing and fixed-argument process
  spawning, mutation tests for config/gitignore/JSON, and explicit threat,
  testing, and performance documentation.
- Added Phase 13 release preparation: beta release process, checksum-producing
  build scripts, Linux desktop metadata, Windows packaging notes, and Linux/
  Windows CI/release workflow coverage.
- Graphics, editing, and local AI features remain unimplemented.
