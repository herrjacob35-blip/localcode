# localcode

localcode is an open-source desktop code editor planned around one principle: AI
features communicate only with language models hosted on the user's own machine.
It is currently in early development (version 0.0.1). The platform layer can
open a native window and show a themed software-rendered toolkit with the original bitmap font and an initial text-buffer editor core on Linux/X11 and Windows;
file/project editing and model integration are not
implemented yet.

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

## License

Licensed under Apache-2.0; see [LICENSE](LICENSE) and [NOTICE](NOTICE).
