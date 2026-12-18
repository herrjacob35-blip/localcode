#!/bin/sh
set -eu
cargo build --release --locked
mkdir -p dist
cp target/release/localcode dist/localcode-x86_64-unknown-linux-gnu
cd dist
sha256sum localcode-x86_64-unknown-linux-gnu > localcode-x86_64-unknown-linux-gnu.sha256