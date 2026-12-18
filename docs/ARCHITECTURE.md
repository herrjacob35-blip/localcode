# Architecture and Phase 2 boundaries

## Module boundaries

The crate is organized by responsibility. `platform` owns operating-system
integration; `gfx`, `font`, and `ui` form the rendering/toolkit layers;
`editor`, `syntax`, and `fs` own editing and project data; `json`, `net`, and
`ai` implement local-model protocols; `diff`, `vcs`, `lsp`, and `config` are
isolated supporting subsystems. `main.rs` is a small binary entry point and
`lib.rs` exposes the library modules.

Phase 0 created the module boundaries and public scaffolds. Phase 1 added a
native window interface and event processing. Phase 2 adds a bounded RGBA
software surface, clipping/painter primitives, image compositing, damage
tracking, and native presentation. Phase 3 adds an original bitmap font,
glyph cache, metrics, and display-width policy. Widgets and editing remain
later phases. Phase 4 adds bounded toolkit state and the Widget/UiEvent
contract for focus, hit testing, layout, scrolling, controls, overlays, and
application panels. Widgets remain data/state components until the editor
view phase adds direct text-buffer rendering. Phase 5 adds a bounded UTF-8
buffer, line index, cursor/selection, history, search/replace, and small
editor view primitives. The native app maps UTF-16 text and key events into
these operations while file/document and syntax surfaces remain separate.
Phase 6 adds project roots and filesystem boundaries: normalized project-jail
paths, iterative bounded directory walks, glob/gitignore matching, atomic
same-directory writes with fsync and permission preservation, state-dir
recovery snapshots, polling change stamps, recent-project state, and bounded
find-in-files. Directory and document UIs remain later phases.
Phase 7 adds language detection and per-line lexer state. The highlighter
returns bounded token spans and only carries state that can affect the next
line, enabling later edit-triggered incremental re-highlighting.
Phase 8 adds bounded JSON and loopback HTTP primitives. JSON parsing rejects
oversized/deep input, HTTP requests enforce loopback policy and socket/body
limits, and chunked/NDJSON/SSE parsing remains isolated from platform UI.
Phase 9 adds local backend abstractions above that protocol layer. Backend
requests are loopback-checked, context is previewable and delimited, cancel
tokens stop response processing, and AI output is held only in session/result
state without any direct file mutation.
Phase 10 separates diff operations from approval UI. Line/inline diffs are
pure bounded operations; hunks carry explicit decisions and verify source
match before application. Git integration uses fixed argument arrays and is
read-only.
Phase 11 adds an optional stdio LSP client behind a setting gate. It frames
JSON-RPC with Content-Length, bounds server output, negotiates a minimal
capability set, and provides diagnostics/hover/definition/completion result
types. It starts no server process unless explicitly enabled.

## Data flow planned for implementation

Platform events will be translated into toolkit events, dispatched to focused
widgets, and converted into editor commands. Commands mutate document buffers
through the editor history layer. The filesystem layer loads and atomically
saves documents; recovery snapshots are stored separately under the local
state directory. Syntax lexing and rendering consume buffer snapshots without
owning or silently mutating document contents.

AI requests will flow from an explicit user action through context construction
and preview, a local-backend interface, bounded HTTP/JSON parsing, and a
reviewable diff. The backend must enforce the loopback policy before opening a
socket. AI output is untrusted and cannot directly modify a buffer. Optional
LSP and git integrations are separate, disabled-by-default components.

The platform boundary returns normalized resize, key, text, mouse, redraw, and
close events; it also accepts title, scale, clipboard, and framebuffer
presentation operations. Rendering flows from `Framebuffer` through
`Damage`-bounded regions to the platform backend. Linux encodes pixels using
the X11 root TrueColor masks and sends bounded ZPixmap requests over the local
Unix socket. Windows converts the framebuffer to top-down BGRX and presents
dirty rectangles through GDI. All operating-system unsafe blocks are confined
to `src/platform/`.

The framebuffer has a 256 MiB allocation limit. Damage rectangles are clipped
to surface bounds, coalesced when adjacent, and collapse to full-surface
damage after excessive fragmentation. X11 supports TrueColor visuals with
16-, 24-, or 32-bit pixels; unsupported visual layouts return an error rather
than guessing channel order.

## Decisions and constraints

- The Cargo dependency sections remain empty. All parsing, UI, networking, and
  platform support must be implemented in this repository using `std` and
  narrowly scoped OS FFI.
- Windows and Linux/X11 are the first targets; macOS is deferred.
- The graphics canvas is not a usable editor; font, UI, editing, and project
  operations remain future phases.
- No shell/terminal feature is planned for v0.0.1; any process launch must use
  fixed argument arrays and remain limited to the approved integrations.
