# Release Process

# Release Process

## Version

Localcode is `0.0.1` in `Cargo.toml`. The beta Git tag is
`v0.0.1-beta`. Create tags only from a clean `main` commit.

## Pre-release checklist

1. Confirm `git status --short --branch` is clean.
2. Run:
   - `cargo fmt --check`
   - `cargo build --locked`
   - `cargo test --all-targets --locked`
   - `cargo clippy --all-targets --locked -- -D warnings`
   - `cargo clippy --target x86_64-pc-windows-gnu --all-targets --locked -- -D warnings`
3. Confirm Cargo dependency sections remain empty.
4. Run `scripts/check_licenses.sh`.
5. With X11 available, run the clipboard/presentation smoke test.
6. Review `CHANGELOG.md`, `docs/PROGRESS.md`, `docs/KNOWN_LIMITATIONS.md`,
   and `docs/THREAT_MODEL.md`.
7. Create and push `v0.0.1-beta`.

## Tagging

```sh
git tag -a v0.0.1-beta -m "localcode v0.0.1-beta"
git push origin v0.0.1-beta
```

The GitHub Release workflow builds Linux x86-64 and Windows x86-64 binaries
and attaches SHA-256 checksum files.

## Artifacts

Linux and Windows builds are standalone beta binaries, not installers.
Windows runtime validation and Linux distribution packaging remain separate
manual steps. Never publish a release with known secret/dependency violations.
