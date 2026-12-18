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
- **Next:** Phase 4 UI toolkit.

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
- **Next:** Phase 5 editor core.

## Phase 5 — Editor core

- **Works:** 256 MiB bounded UTF-8 buffer, byte-boundary-safe insert/delete,
  naive-to-line-start line index, cursor and ordered selection types,
  64-cursor limit, undo/redo history, plain/case/whole-word search, reverse
  replacement, tab/space indentation, stack-free bracket matching, line
  comment helpers, indentation fold regions, gutter sizing, UTF-8/binary
  encoding detection, LF/CRLF/ mixed line-ending detection, word boundaries,
  whitespace cleanup, keymap actions, large-file threshold, and visible
  viewport state. The native app now inserts and deletes text, tracks cursor
  line/column, and exposes undo/redo through the editor model.
- **Stubbed:** multi-cursor editing, column selection, zoom, wrap, search UI,
  gutter markers, file-backed documents, and editor rendering beyond the
  small text-input surface remain future phases.
- **Next:** Phase 6 files and project operations.

## Phase 6 — Files and project

- **Works:** project opening and canonical roots, project-jail path
  normalization, iterative bounded directory walking with symlink avoidance,
  `*`/`?` and simple gitignore matching, 256 MiB atomic same-directory writes
  with fsync and permission preservation, read-only target checks, state-dir
  recovery snapshots, polling file stamps, recent-project state, permissions,
  bounded find-in-files, and startup project-path display.
- **Stubbed:** native explorer UI, multi-tab document loading, session restore
  persistence, quick-open UI, rename/delete confirmation, external-change
  reload/overwrite/compare actions, and background find-in-files threading
  remain future work.
- **Next:** Phase 7 incremental syntax highlighting.

## Phase 7 — Syntax highlighting

- **Works:** language detection from extensions, filenames, and shebangs;
  per-line normal/string/block-comment lexer state; incremental re-highlight
  storage; keyword/string/number/comment/operator token spans; and lexers for
  Rust, Python, C/C++, JSON, TOML, YAML, Shell, Markdown, and plain text.
- **Stubbed:** exact regex/token boundary behavior, Markdown nested constructs,
  embedded-language regions, and automatic redraw integration with the editor
  view remain future work.
- **Next:** Phase 8 JSON and networking.

## Phase 8 — JSON and networking

- **Works:** bounded JSON null/bool/number/string/array/object values, depth
  and size limits, recursive-descent parsing, escaping writer, JSON Pointer
  resolve, loopback-only host checks, HTTP URL parsing, HTTP/1.1 request
  encoding and response reading, chunked transfer decoding, NDJSON and SSE
  parsing, and a localhost mock Ollama/OpenAI-compatible server example.
- **Stubbed:** HTTPS/TLS, DNS rebinding defenses beyond loopback policy,
  multipart, proxy support, and full streaming socket integration into the
  AI session remain future work.
- **Next:** Phase 9 local AI.

## Phase 9 — Local AI

- **Works:** `LocalBackend` interface, Ollama `/api/tags` and `/api/chat`,
  llama.cpp OpenAI-compatible `/v1/models` and `/v1/chat/completions`, model
  metadata and capability detection, bounded context assembly, exact preview
  text with untrusted delimiters, explain/fix/refactor/document/test templates,
  approximate token budgeting, thread-safe cancellation, saved/deleted local
  chat history, inline-completion debounce state, and chat panel state.
- **Stubbed:** live UI streaming, server model picker UI, project-snippet
  gathering, inline ghost text integration, AI chat panel rendering, and
  approval-only diff application remain future work.
- **Next:** Phase 11 optional LSP.

## Phase 10 — Diff and VCS

- **Works:** bounded Myers-style line diff, shortest-edit-script operations,
  inline character diff, pending/accepted/rejected hunk state, source
  validation before hunk application, unified/side-by-side diff view state,
  fixed-argument read-only `git status` and `git diff`, porcelain status parsing,
  and per-line added/modified/deleted gutter markers.
- **Stubbed:** diff widget rendering, hunk offset rebasing, conflict-aware patch
  application, rename/working-copy detail, and live git watcher/gutter refresh
  remain future work.
- **Next:** Phase 12 hardening.

## Phase 11 — Optional LSP

- **Works:** JSON-RPC 2.0 request/notification/response types, Content-Length
  stdio transport with bounded headers and bodies, fixed-argument LSP server
  process startup, capability negotiation, diagnostics parsing, and hover,
  definition, and completion request helpers. LSP remains disabled by default
  and returns a disabled client when gated off.
- **Stubbed:** didOpen/didChange/didClose document synchronization, diagnostics
  UI, hover/definition/completion UI, server configuration, restart, and
  cancellation are not yet implemented.
- **Next:** Phase 13 release.

## Phase 12 — Hardening

- **Works:** panic-hook crash reports under the state directory without file
  contents or prompts, panic location/version/OS/backtrace metadata, safe-mode
  settings that disable AI/LSP/non-loopback/in-place completion behavior,
  bounded key=value config parsing, fixed-argument process spawning, mutation
  tests for JSON/config/gitignore inputs, existing network-policy tests,
  high-contrast/focus toolkit primitives, and explicit threat/performance docs.
- **Stubbed:** crash report UI, recovery snapshot restoration, full fuzz
  harnesses for every parser, accessibility automation, and measured performance
  benchmarks remain future work.
- **Next:** completed release preparation.

## Phase 13 — Release

- **Works:** release/version process, Linux and Windows build scripts,
  SHA-256 checksum generation, Linux desktop metadata, Windows packaging
  notes, Linux/Windows CI and tag-triggered GitHub Release workflow, beta
  changelog content, and a documented manual pre-release checklist.
- **Stubbed:** runtime-validated Windows builds, install packages/signing,
  screenshots, and final UI/editor usability remain outside the Phase 13
  repository skeleton.
- **Status:** `v0.0.1-beta` release preparation is complete; the beta tag
  is created and pushed as the final release operation.

This is still not a usable code editor or release-quality beta.
