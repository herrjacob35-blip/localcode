// SPDX-License-Identifier: Apache-2.0
//! Shared clipboard text contract and bounds.

use crate::error::{Error, Result};

/// Maximum plain-text clipboard payload accepted by a platform backend.
pub const MAX_CLIPBOARD_BYTES: usize = 16_000;

/// Rejects clipboard text that would exceed the shared backend limit.
pub fn validate_text(text: &str) -> Result<()> {
    if text.len() > MAX_CLIPBOARD_BYTES {
        return Err(Error::new("clipboard text exceeds the 16 KiB limit"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{validate_text, MAX_CLIPBOARD_BYTES};

    #[test]
    fn clipboard_text_is_bounded_at_the_backend_limit() {
        let accepted = "a".repeat(MAX_CLIPBOARD_BYTES);
        let rejected = "a".repeat(MAX_CLIPBOARD_BYTES + 1);
        assert!(validate_text(&accepted).is_ok());
        assert!(validate_text(&rejected).is_err());
    }
}
