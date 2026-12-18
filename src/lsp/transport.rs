// SPDX-License-Identifier: Apache-2.0
//! LSP stdio Content-Length framing.

use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};

use crate::error::{Error, Result};

pub const MAX_LSP_MESSAGE: usize = 16 * 1024 * 1024;
pub const MAX_HEADER: usize = 4096;

pub struct LspTransport {
    child: Child,
    stdin: std::process::ChildStdin,
    stdout: std::process::ChildStdout,
}

impl LspTransport {
    pub fn spawn(server: &str, args: &[String], root: &std::path::Path) -> Result<Self> {
        if server.is_empty() || server.len() > 4096 {
            return Err(Error::new("LSP server path is invalid"));
        }
        if args.len() > 128 {
            return Err(Error::new("LSP server arguments exceed the limit"));
        }
        let mut command = Command::new(server);
        command
            .args(args)
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = command.spawn().map_err(|error| {
            crate::error::Error::from(error).context("could not start the LSP server")
        })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| Error::new("LSP stdin is unavailable"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| Error::new("LSP stdout is unavailable"))?;
        Ok(Self {
            child,
            stdin,
            stdout,
        })
    }
    pub fn send(&mut self, body: &[u8]) -> Result<()> {
        if body.len() > MAX_LSP_MESSAGE {
            return Err(Error::new("LSP message exceeds the size limit"));
        }
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        self.stdin.write_all(header.as_bytes()).map_err(|error| {
            crate::error::Error::from(error).context("could not write LSP message")
        })?;
        self.stdin.write_all(body).map_err(|error| {
            crate::error::Error::from(error).context("could not write LSP body")
        })?;
        self.stdin.flush().map_err(|error| {
            crate::error::Error::from(error).context("could not flush LSP transport")
        })?;
        Ok(())
    }
    pub fn receive(&mut self) -> Result<Vec<u8>> {
        let mut content_length = None;
        let mut header_bytes = 0;
        loop {
            let mut line = Vec::new();
            for _ in 0..=MAX_HEADER {
                let mut byte = [0_u8; 1];
                let read = self.stdout.read(&mut byte).map_err(|error| {
                    crate::error::Error::from(error).context("could not read LSP header")
                })?;
                if read == 0 {
                    return Err(Error::new("LSP server closed unexpectedly"));
                }
                header_bytes += 1;
                if header_bytes > MAX_HEADER {
                    return Err(Error::new("LSP header exceeds the size limit"));
                }
                line.push(byte[0]);
                if line.ends_with(b"\r\n") {
                    break;
                }
            }
            if line == b"\r\n" {
                break;
            }
            let line_text =
                std::str::from_utf8(&line).map_err(|_| Error::new("LSP header is not UTF-8"))?;
            if let Some(value) = line_text.strip_prefix("Content-Length:") {
                content_length = Some(
                    value
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| Error::new("LSP content length is invalid"))?,
                );
            }
        }
        let length = content_length.ok_or_else(|| Error::new("LSP content length is missing"))?;
        if length > MAX_LSP_MESSAGE {
            return Err(Error::new("LSP message exceeds the size limit"));
        }
        let mut body = vec![0; length];
        self.stdout
            .read_exact(&mut body)
            .map_err(|error| crate::error::Error::from(error).context("could not read LSP body"))?;
        Ok(body)
    }
}

impl Drop for LspTransport {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
