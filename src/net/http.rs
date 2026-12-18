// SPDX-License-Identifier: Apache-2.0
//! Small HTTP/1.1 client for loopback model servers.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpStream;

use crate::error::{Error, Result};

use super::limits::Limits;
use super::loopback;
use super::timeouts::Timeouts;
use super::url::Url;

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: String,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn get() -> Self {
        Self {
            method: "GET".to_owned(),
            headers: BTreeMap::new(),
            body: Vec::new(),
        }
    }
    pub fn post(body: &[u8]) -> Self {
        let mut headers = BTreeMap::new();
        headers.insert("Content-Type".to_owned(), "application/json".to_owned());
        headers.insert("Content-Length".to_owned(), body.len().to_string());
        Self {
            method: "POST".to_owned(),
            headers,
            body: body.to_vec(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct HttpClient {
    pub limits: Limits,
    pub timeouts: Timeouts,
    pub allow_non_loopback: bool,
}

impl HttpClient {
    pub fn request(&self, url: &Url, request: &HttpRequest) -> Result<HttpResponse> {
        loopback::check_host(&url.host, self.allow_non_loopback)?;
        let address = (url.host.as_str(), url.port);
        let mut stream = TcpStream::connect(address).map_err(|error| {
            crate::error::Error::from(error).context("could not connect to the local model server")
        })?;
        stream
            .set_read_timeout(Some(self.timeouts.read))
            .map_err(|error| {
                crate::error::Error::from(error).context("could not set HTTP read timeout")
            })?;
        stream
            .set_write_timeout(Some(self.timeouts.write))
            .map_err(|error| {
                crate::error::Error::from(error).context("could not set HTTP write timeout")
            })?;

        let mut encoded = format!(
            "{} {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\n",
            request.method, url.path, url.host, url.port
        );
        for (name, value) in &request.headers {
            if name.len() + value.len() > self.limits.header_bytes {
                return Err(Error::new("HTTP request header exceeds the size limit"));
            }
            encoded.push_str(&format!("{name}: {value}\r\n"));
        }
        encoded.push_str("\r\n");
        stream.write_all(encoded.as_bytes()).map_err(|error| {
            crate::error::Error::from(error).context("could not write HTTP headers")
        })?;
        stream.write_all(&request.body).map_err(|error| {
            crate::error::Error::from(error).context("could not write HTTP body")
        })?;
        self.read_response(&mut stream)
    }

    fn read_response(&self, stream: &mut TcpStream) -> Result<HttpResponse> {
        let mut header = Vec::new();
        let mut one = [0_u8; 1];
        while header.len() < self.limits.header_bytes {
            stream.read_exact(&mut one).map_err(|error| {
                crate::error::Error::from(error).context("could not read HTTP headers")
            })?;
            header.push(one[0]);
            if header.ends_with(b"\r\n\r\n") {
                break;
            }
        }
        if !header.ends_with(b"\r\n\r\n") {
            return Err(Error::new("HTTP response header exceeds the size limit"));
        }
        let header_text = std::str::from_utf8(&header)
            .map_err(|_| Error::new("HTTP response header is not UTF-8"))?;
        let mut lines = header_text.split("\r\n");
        let status_line = lines
            .next()
            .ok_or_else(|| Error::new("HTTP response status line is missing"))?;
        let status = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|status| status.parse::<u16>().ok())
            .ok_or_else(|| Error::new("HTTP response status is invalid"))?;
        let mut headers = BTreeMap::new();
        for line in lines {
            if line.is_empty() {
                break;
            }
            if let Some((name, value)) = line.split_once(':') {
                headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_owned());
            }
        }
        let mut body = Vec::new();
        if let Some(length) = headers.get("content-length") {
            let length = length
                .parse::<usize>()
                .map_err(|_| Error::new("HTTP content length is invalid"))?;
            if length > self.limits.body_bytes {
                return Err(Error::new("HTTP body exceeds the size limit"));
            }
            body.resize(length, 0);
            stream.read_exact(&mut body).map_err(|error| {
                crate::error::Error::from(error).context("could not read HTTP body")
            })?;
        } else if headers
            .get("transfer-encoding")
            .is_some_and(|value| value.eq_ignore_ascii_case("chunked"))
        {
            let mut raw = Vec::new();
            let mut buffer = [0_u8; 4096];
            loop {
                match stream.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        raw.extend_from_slice(&buffer[..count]);
                        if raw.len() > self.limits.body_bytes {
                            return Err(Error::new("HTTP body exceeds the size limit"));
                        }
                    }
                    Err(error) => {
                        return Err(crate::error::Error::from(error)
                            .context("could not read chunked HTTP body"))
                    }
                }
            }
            body = super::chunked::decode(&raw, self.limits.body_bytes)?;
        } else {
            let mut buffer = [0_u8; 4096];
            loop {
                match stream.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => {
                        body.extend_from_slice(&buffer[..count]);
                        if body.len() > self.limits.body_bytes {
                            return Err(Error::new("HTTP body exceeds the size limit"));
                        }
                    }
                    Err(error) => {
                        return Err(
                            crate::error::Error::from(error).context("could not read HTTP body")
                        )
                    }
                }
            }
        }
        Ok(HttpResponse {
            status,
            headers,
            body,
        })
    }
}
