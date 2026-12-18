// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn non_loopback_is_denied_by_default_and_explicit_opt_in() {
        assert!(localcode::net::loopback::check_host("127.0.0.1", false).is_ok());
        assert!(localcode::net::loopback::check_host("localhost", false).is_ok());
        assert!(localcode::net::loopback::check_host("example.com", false).is_err());
        assert!(localcode::net::loopback::check_host("example.com", true).is_ok());
    }
}
