// SPDX-License-Identifier: Apache-2.0
//! Application startup and top-level command dispatch.

use crate::cli::{self, Request};
use crate::error::Result;
use crate::logging;
use crate::paths::DirectorySet;

/// Parses startup arguments and dispatches the supported startup request.
pub fn run() -> Result<()> {
    match cli::parse(std::env::args_os().skip(1))? {
        Request::Help => {
            println!("{}", cli::HELP);
        }
        Request::Version => {
            println!("localcode {}", crate::version::VERSION);
        }
        Request::Launch(options) => {
            let directories = DirectorySet::resolve(options.config_dir)?;
            logging::init(&directories.state)?;
            logging::log("INFO", "localcode startup")?;
            if options.safe_mode {
                println!("localcode safe mode is enabled");
            }
            if let Some(path) = options.project {
                println!(
                    "Phase 0 scaffold: project opening is not available yet ({})",
                    path.display()
                );
            } else {
                println!("localcode Phase 0 scaffold; the editor window is not available yet");
            }
        }
    }
    Ok(())
}
