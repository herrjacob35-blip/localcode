// SPDX-License-Identifier: Apache-2.0
//! Loopback-only AI network policy.

use crate::error::{Error, Result};

pub fn is_loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host == "127.0.0.1"
        || host == "::1"
        || host
            .parse::<std::net::Ipv4Addr>()
            .is_ok_and(|address| address.octets()[0] == 127)
}

pub fn check_host(host: &str, allow_non_loopback: bool) -> Result<()> {
    if is_loopback(host) || allow_non_loopback {
        Ok(())
    } else {
        Err(Error::new("network access is restricted to loopback hosts"))
    }
}
