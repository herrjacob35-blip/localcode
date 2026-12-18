// SPDX-License-Identifier: Apache-2.0
//! Fixed-argument child process spawning.

use std::path::Path;
use std::process::{Child, Command};

use crate::error::{Error, Result};

pub fn spawn_fixed(program: &str, args: &[String], working_dir: &Path) -> Result<Child> {
    if program.is_empty() || program.len() > 4096 {
        return Err(Error::new("child process path is invalid"));
    }
    if args.len() > 128 {
        return Err(Error::new("child process argument count exceeds the limit"));
    }
    if args.iter().any(|arg| arg.len() > 4096) {
        return Err(Error::new("child process argument exceeds the size limit"));
    }
    Command::new(program)
        .args(args)
        .current_dir(working_dir)
        .spawn()
        .map_err(|error| {
            crate::error::Error::from(error).context("could not start fixed-argument process")
        })
}
