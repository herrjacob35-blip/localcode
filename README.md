# localcode

localcode is an open-source desktop code editor planned around one principle: AI
features communicate only with language models hosted on the user's own machine.
It is currently an early development scaffold (version 0.0.1); the graphical
editor and model integration are not implemented yet.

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

There is no graphical interface to capture yet. Add screenshots here when the
first usable editor build is available.

## License

Licensed under Apache-2.0; see [LICENSE](LICENSE) and [NOTICE](NOTICE).
