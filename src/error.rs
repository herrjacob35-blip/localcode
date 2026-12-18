// SPDX-License-Identifier: Apache-2.0
//! Crate-wide error type with contextual causes.

use std::error::Error as StdError;
use std::fmt;

/// Error carrying a user-facing message and an optional underlying cause.
#[derive(Debug)]
pub struct Error {
    message: String,
    source: Option<Box<dyn StdError + Send + Sync>>,
}

/// Result type used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Creates an error with a plain-language message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            source: None,
        }
    }

    /// Adds context while preserving this error as the cause.
    pub fn context(self, message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            source: Some(Box::new(self)),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        self.source
            .as_deref()
            .map(|error| error as &(dyn StdError + 'static))
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self {
            message: error.to_string(),
            source: Some(Box::new(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Error;
    use std::error::Error as StdError;

    #[test]
    fn context_preserves_the_original_cause() {
        let error = Error::new("outer").context("inner");
        assert_eq!(error.to_string(), "inner");
        assert_eq!(
            error.source().map(ToString::to_string).as_deref(),
            Some("outer")
        );
    }
}
