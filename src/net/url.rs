// SPDX-License-Identifier: Apache-2.0
//! Small HTTP URL parser.

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub path: String,
}

impl Url {
    pub fn parse(input: &str) -> Result<Self> {
        if input.len() > 4096 {
            return Err(Error::new("URL exceeds the size limit"));
        }
        let (scheme, rest) = input
            .split_once("://")
            .ok_or_else(|| Error::new("URL must include http://"))?;
        if scheme != "http" {
            return Err(Error::new("only plain HTTP URLs are supported"));
        }
        let (authority, path) = if let Some(slash) = rest.find('/') {
            (&rest[..slash], &rest[slash..])
        } else {
            (rest, "/")
        };
        if authority.is_empty() || authority.len() > 1024 {
            return Err(Error::new("URL authority is invalid"));
        }
        let (host, port) = if authority.starts_with('[') {
            let close = authority
                .find(']')
                .ok_or_else(|| Error::new("URL authority is invalid"))?;
            let host = authority[1..close].to_owned();
            let port = if authority.as_bytes().get(close + 1) == Some(&b':') {
                authority[close + 2..]
                    .parse()
                    .map_err(|_| Error::new("URL port is invalid"))?
            } else {
                80
            };
            (host, port)
        } else if let Some((host, port)) = authority.rsplit_once(':') {
            (
                host.to_owned(),
                port.parse()
                    .map_err(|_| Error::new("URL port is invalid"))?,
            )
        } else {
            (authority.to_owned(), 80)
        };
        if host.is_empty() {
            return Err(Error::new("URL host is empty"));
        }
        Ok(Self {
            scheme: scheme.to_owned(),
            host,
            port,
            path: path.to_owned(),
        })
    }
}
