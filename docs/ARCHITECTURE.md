# Architecture and Phase 1 boundaries

## Module boundaries

The crate is organized by responsibility. `platform` owns operating-system
integration; `gfx`, `font`, and `ui` form the rendering/toolkit layers;
`editor`, `syntax`, and `fs` own editing and project data; `json`, `net`, and
`ai` implement local-model protocols; `diff`, `vcs`, `lsp`, and `config` are
isolated supporting subsystems. `main.rs` is a small binary entry point and
`lib.rs` exposes the library modules.

Phase 0 created the module boundaries and public scaffolds. Phase 1 adds a
native window interface and event processing; most non-platform modules still
contain no product behavior. The native window is blank because graphics and
widgets are later phases.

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

The Phase 1 platform boundary returns normalized resize, key, text, mouse,
redraw, and close events and accepts title, scale, and clipboard operations.
Linux speaks a bounded X11 subset over a local Unix socket; Windows calls a
small declared Win32 API surface. All operating-system unsafe blocks are
confined to `src/platform/`.

## Decisions and constraints

- The Cargo dependency sections remain empty. All parsing, UI, networking, and
  platform support must be implemented in this repository using `std` and
  narrowly scoped OS FFI.
- Windows and Linux/X11 are the first targets; macOS is deferred.
- Phase 1 deliberately does not claim that the editor is usable. Work proceeds
  in the order documented by the product specification.
- No shell/terminal feature is planned for v0.0.1; any process launch must use
  fixed argument arrays and remain limited to the approved integrations.
