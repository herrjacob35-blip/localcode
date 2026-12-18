// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn loopback_http_get_round_trip() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
        let port = listener.local_addr().expect("address").port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut request = [0; 1024];
            let count = stream.read(&mut request).expect("read");
            assert!(String::from_utf8_lossy(&request[..count]).contains("GET /api/tags"));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 13\r\n\r\n{\"models\":[]}")
                .expect("write");
        });
        let url =
            localcode::net::Url::parse(&format!("http://127.0.0.1:{port}/api/tags")).expect("URL");
        let response = localcode::net::HttpClient::default()
            .request(&url, &localcode::net::HttpRequest::get())
            .expect("response");
        server.join().expect("server");
        assert_eq!(response.status, 200);
        assert_eq!(response.body, br#"{"models":[]}"#);
    }
}
