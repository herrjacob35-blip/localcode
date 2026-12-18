# Contributing

Contributions are welcome. The project is currently a Phase 0 scaffold; check
`docs/PROGRESS.md` before choosing work so changes follow the implementation
phases.

## Development rules

- Use only Rust `std`, `core`, `alloc`, and narrowly scoped OS FFI. Cargo
  dependency sections must remain empty.
- Keep each Rust file focused and under 400 lines. Put
  `// SPDX-License-Identifier: Apache-2.0` on the first line.
- Avoid `unwrap()`/`expect()` in production paths, document public items, and
  explain non-obvious algorithms.
- Run `cargo fmt --check`, `cargo build --locked`, and `cargo test --locked`.

## Extending the editor

New languages belong in a dedicated `syntax/lang_*.rs` module and should be
registered through language detection with lexer tests. Commands should be
added to the command registry rather than wired directly to individual
widgets. Widgets belong in `ui/`, implement the shared widget contract, and
must remain keyboard-operable. User themes should follow the format described
in `docs/THEMING.md`.

Please include focused tests and update `docs/PROGRESS.md` and
`CHANGELOG.md` when completing a phase-level feature.
