# Known Limitations

This repository is early development. It can show a simple software-rendered
canvas in a native Linux/X11 or Windows window, but its toolkit state is not
yet connected to an editor, file/project operations, syntax highlighting, a network
client, or an AI assistant. No release binary is available.

The original bitmap font currently covers ASCII, selected Latin-1, common
editor symbols, and box-drawing characters. Complex shaping, ligatures,
grapheme clusters, and right-to-left layout are not implemented.

The Phase 5 editor core provides text-buffer operations but the full multi-tab
editor, column selection, zoom, wrapping, find UI, gutter, file loading, and
document save behavior are not yet implemented.

Phase 6 provides filesystem APIs but not yet a project explorer, tabbed file
loading/saving UI, quick open, background find-in-files, external-change
dialogs, or persisted session restore.

Phase 7 syntax highlighting is lexically bounded and not semantically complete:
it does not parse embedded languages, perform full Markdown parsing, or cover
every language-specific literal and edge case.

Phase 8 networking is plain HTTP only: HTTPS/TLS, proxies, and remote hosts
require future implementation or explicit opt-in policy work. Streaming is
parsed into bounded protocol primitives but is not yet integrated into an AI
session or cancellable UI.

Phase 9 provides AI backend/session primitives but not yet a live chat panel,
model picker UI, project context search, inline ghost text, or AI diff
application UI. AI output is never applied directly.

Phase 10 diff code provides data structures and fixed git invocations but
diff/hunk widgets, live gutter refresh, and rename/conflict handling are not
yet complete.

Phase 11 LSP support is not document-synchronized yet. It cannot provide
live diagnostics or hover/definition/completion until didOpen/didChange,
notification handling, and editor-LSP transport integration are implemented.

Phase 12 provides crash-report and safe-mode foundations, but it does not yet
automatically restore recovery snapshots, run full parser fuzz harnesses, or
provide benchmark automation and accessibility UI automation.

Phase 13 provides release metadata and standalone binaries, but Windows runtime
validation, installer/signing, screenshots, and complete editor usability are
not claimed. Beta artifacts should be marked development builds.

Planned limitations for the first release include no macOS support, no terminal,
limited original-font Unicode coverage, and no complex text shaping or
right-to-left layout. The current X11 backend delivers raw keycodes rather than
layout-translated text, supports clipboard payloads only up to 16 KiB, and
renders only common TrueColor visual formats.
Windows has only been cross-compiled in this environment, not runtime-tested.
These limitations will be revised as implementation progresses; planned
behavior must not be mistaken for shipped functionality.
