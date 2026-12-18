// SPDX-License-Identifier: Apache-2.0
//! Command-line argument parsing.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::error::{Error, Result};

/// Command-line request selected by the user.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    /// Print usage information.
    Help,
    /// Print the application version.
    Version,
    /// Start the application with the selected options.
    Launch(Options),
}

/// Options that configure application startup.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// Start with default settings and disable optional integrations.
    pub safe_mode: bool,
    /// Use an explicit configuration directory.
    pub config_dir: Option<PathBuf>,
    /// Project path supplied at startup.
    pub project: Option<PathBuf>,
}

/// Short usage text for the command-line interface.
pub const HELP: &str = "Usage: localcode [OPTIONS] [PATH]\n\
Options:\n\
  --help             Show this help\n\
  --version          Show the version\n\
  --safe-mode        Start with optional features disabled\n\
  --config-dir PATH  Use a configuration directory";

/// Parses command-line arguments without requiring UTF-8 project paths.
pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Request> {
    let mut args = args.into_iter();
    let mut options = Options::default();
    let mut show_help = false;
    let mut show_version = false;

    while let Some(argument) = args.next() {
        if argument == "--help" || argument == "-h" {
            show_help = true;
        } else if argument == "--version" || argument == "-V" {
            show_version = true;
        } else if argument == "--safe-mode" {
            options.safe_mode = true;
        } else if argument == "--config-dir" {
            let value = args
                .next()
                .ok_or_else(|| Error::new("--config-dir requires a path"))?;
            options.config_dir = Some(PathBuf::from(value));
        } else if argument.to_string_lossy().starts_with('-') {
            return Err(Error::new(format!(
                "unknown option: {}",
                argument.to_string_lossy()
            )));
        } else if options.project.is_some() {
            return Err(Error::new("only one project path may be provided"));
        } else {
            options.project = Some(PathBuf::from(argument));
        }
    }

    if show_help {
        Ok(Request::Help)
    } else if show_version {
        Ok(Request::Version)
    } else {
        Ok(Request::Launch(options))
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, Options, Request};
    use std::ffi::OsString;
    use std::path::PathBuf;

    #[test]
    fn parses_safe_mode_and_project_path() {
        let request = parse([OsString::from("--safe-mode"), OsString::from("project")])
            .expect("valid arguments");
        assert_eq!(
            request,
            Request::Launch(Options {
                safe_mode: true,
                config_dir: None,
                project: Some(PathBuf::from("project")),
            })
        );
    }

    #[test]
    fn rejects_config_dir_without_value() {
        assert!(parse([OsString::from("--config-dir")]).is_err());
    }
}
