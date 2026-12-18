# localcode

localcode is an open-source desktop code editor planned around one principle: AI
features communicate only with language models hosted on the user's own machine.
It is currently in early development (version 0.0.1). The platform layer can
open a native window and show a themed toolkit with the original bitmap font,
an initial text-buffer core, and project-path handling on Linux/X11 and Windows.
File/project editing and model integration are not implemented yet. For local
protocol testing, `cargo run --example mock_model_server` starts a loopback-only
mock server on port 11434.

## Build

Install the stable Rust toolchain, then run:

```sh
cargo build
cargo test
cargo run -- --help
```

No third-party Rust crates are used. Linux/X11 and Windows are the first planned
desktop targets; macOS support is deferred.

## Local models and privacy

The planned AI backends target a local Ollama or llama.cpp-compatible server.
Network access is intended to be loopback-only by default. There is no cloud
service, API key, telemetry, or update check. AI context will be previewed, and
suggestions will require explicit user approval. These product controls are
planned, not present in this scaffold.

## Screenshots

The current window displays only a dark graphics-test canvas. Add screenshots
here when the first usable editor build is available.

## Beta release status

Version `0.0.1-beta` is a development beta: native windowing, graphics, the
original font, toolkit, editor buffer, filesystem primitives, syntax
highlighting, JSON/networking, AI foundations, diff/VCS, LSP, and hardening
are present as repository phases, but file/project editing UI and complete
release usability remain outside this skeleton.

## License

Licensed under Apache-2.0; see [LICENSE](LICENSE) and [NOTICE](NOTICE).
