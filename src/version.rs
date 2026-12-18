// SPDX-License-Identifier: Apache-2.0
//! Application version constants.

/// Current package version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn package_version_is_available() {
        assert_eq!(super::VERSION, env!("CARGO_PKG_VERSION"));
    }
}
