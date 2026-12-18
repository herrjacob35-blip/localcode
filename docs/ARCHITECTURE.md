# Architecture and Phase 0 boundaries

## Module boundaries

The crate is organized by responsibility. `platform` owns operating-system
integration; `gfx`, `font`, and `ui` form the rendering/toolkit layers;
`editor`, `syntax`, and `fs` own editing and project data; `json`, `net`, and
`ai` implement local-model protocols; `diff`, `vcs`, `lsp`, and `config` are
isolated supporting subsystems. `main.rs` is a small binary entry point and
`lib.rs` exposes the library modules.

This phase creates the module boundaries and public scaffolds only. Most
modules intentionally contain no product behavior yet. The initial executable
supports help/version and reports that graphical startup is not implemented.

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

## Decisions and constraints

- The Cargo dependency sections remain empty. All parsing, UI, networking, and
  platform support must be implemented in this repository using `std` and
  narrowly scoped OS FFI.
- Windows and Linux/X11 are the first targets; macOS is deferred.
- Phase 0 deliberately does not claim that the editor is usable. Work proceeds
  in the order documented by the product specification.
- No shell/terminal feature is planned for v0.0.1; any process launch must use
  fixed argument arrays and remain limited to the approved integrations.
