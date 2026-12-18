# Testing

Run the current checks from the repository root:

```sh
cargo build
cargo test
```

The CI workflow runs these on Linux and Windows. The Phase 0 license audit
checks every Rust source file for the required SPDX header and rejects entries
in Cargo dependency sections.

The full planned test suite includes buffer property tests, parser mutation
tests, atomic-save/recovery/path-safety tests, a network policy test, and local
mock-server tests. Most are scaffolds and do not yet validate product behavior.
Before a release, run the complete suite and manually verify safe opening,
editing, saving, recovery, local model streaming, cancellation, and approval of
AI-generated diffs.
