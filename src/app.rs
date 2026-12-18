// SPDX-License-Identifier: Apache-2.0
//! Application startup and top-level command dispatch.

use crate::cli::{self, Request};
use crate::error::Result;
use crate::logging;
use crate::paths::DirectorySet;
use crate::platform::{self, PlatformEvent, WindowConfig};
use std::time::Duration;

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
            let mut window = platform::open_window(WindowConfig::default())?;
            if let Some(path) = options.project {
                logging::log(
                    "INFO",
                    &format!("project path supplied: {}", path.display()),
                )?;
            }
            loop {
                if window.poll_event(Duration::from_secs(60))?
                    == Some(PlatformEvent::CloseRequested)
                {
                    break;
                }
            }
        }
    }
    Ok(())
}
