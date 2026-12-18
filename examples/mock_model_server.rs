// SPDX-License-Identifier: Apache-2.0
//! Small local-only mock Ollama/OpenAI-compatible server.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

fn main() {
    let listener = match TcpListener::bind(("127.0.0.1", 11434)) {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("could not start mock model server: {error}");
            return;
        }
    };
    println!("mock model server listening on http://127.0.0.1:11434");
    for connection in listener.incoming() {
        let Ok(mut stream) = connection else { continue };
        thread::spawn(move || {
            let mut request = [0_u8; 4096];
            let Ok(count) = stream.read(&mut request) else {
                return;
            };
            let request_text = String::from_utf8_lossy(&request[..count]);
            let first_line = request_text.lines().next().unwrap_or("");
            let (body, content_type) = if first_line.contains("/api/tags") {
                (
                    r#"{"models":[{"name":"mock-model","model":"mock-model"}]}"#.to_owned(),
                    "application/json",
                )
            } else if first_line.contains("/v1/models") {
                (
                    r#"{"data":[{"id":"mock-model","object":"model"}]}"#.to_owned(),
                    "application/json",
                )
            } else if first_line.contains("/api/chat") {
                (r#"{"model":"mock-model","message":{"role":"assistant","content":"hello"},"done":true}"#.to_owned(), "application/x-ndjson")
            } else if first_line.contains("/v1/chat/completions") {
                (
                    "data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\n".to_owned(),
                    "text/event-stream",
                )
            } else {
                (r#"{"error":"not found"}"#.to_owned(), "application/json")
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(response.as_bytes());
        });
    }
}
