# Testing

Run the current checks from the repository root:

```sh
cargo build
cargo test
```

The CI workflow runs these on Linux and Windows. The Phase 0 license audit
checks every Rust source file for the required SPDX header and rejects entries
in Cargo dependency sections.

Platform checks can be run with:

```sh
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --target x86_64-pc-windows-gnu --all-targets --locked -- -D warnings
```

With an available local X11 display, `cargo run` opens the native platform
window and draws the graphics-test canvas. X11 clipboard and framebuffer
presentation can be smoke-tested without changing normal test behavior by
setting `LOCALCODE_TEST_X11=1` and running
`cargo test --lib x11_clipboard_and_framebuffer_smoke_if_explicitly_enabled`.

With an X11 display, run `cargo run --example widget_gallery` to open the
native toolkit gallery. Layout tests cover split/inset layout, focus cycling,
scroll clamping, text input, and checkbox state.
Buffer tests cover UTF-8 insert/delete, line-index consistency, and
hand-written seeded property sequences for random edits.
Filesystem tests cover atomic replacement, read-only targets, recovery snapshots,
project traversal normalization, and gitignore-style negation.
Syntax tests cover language detection across all supported families and
deterministic incremental state for Rust block comments.
JSON/network tests cover parsing/writing/pointers, malformed/deep JSON,
mutation fuzzing, loopback policy, chunked decoding, and a loopback HTTP socket.
AI tests cover untrusted context delimiters, local history save/delete, and
Ollama model discovery against a loopback socket.
Diff tests cover line operations, inline differences, and accepted/rejected
hunk application.
LSP tests cover JSON-RPC encoding, capability parsing, and diagnostic ranges.
Hardening tests cover panic-report path, bounded config parsing, safe-mode
defaults, and mutation-style gitignore input.
Release tests additionally run the license audit, strict formatting, clippy,
Linux/Windows build checks, and X11 smoke where available.

The full planned test suite includes buffer property tests, parser mutation
tests, atomic-save/recovery/path-safety tests, a network policy test, and local
mock-server tests. Most are scaffolds and do not yet validate product behavior.
Before a release, run the complete suite and manually verify safe opening,
editing, saving, recovery, local model streaming, cancellation, and approval of
AI-generated diffs.
