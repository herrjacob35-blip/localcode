// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn malformed_chunked_input_returns_error() {
        assert!(localcode::net::chunked::decode(b"not-a-size\r\n", 1024).is_err());
        assert!(localcode::net::chunked::decode(b"5\r\nabc\r\n", 1024).is_err());
        assert_eq!(
            localcode::net::chunked::decode(b"3\r\nabc\r\n0\r\n\r\n", 1024).expect("chunk"),
            b"abc"
        );
    }
}
