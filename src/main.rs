// SPDX-License-Identifier: Apache-2.0
//! Binary entry point; application wiring lives in the library.

fn main() {
    if let Err(error) = localcode::app::run() {
        eprintln!("localcode: {error}");
        std::process::exit(1);
    }
}
