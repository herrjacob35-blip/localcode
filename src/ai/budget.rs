// SPDX-License-Identifier: Apache-2.0
//! Approximate token budget based on UTF-8 characters.

pub fn approximate_tokens(text: &str) -> usize {
    text.chars().count().div_ceil(4)
}

pub fn truncate_to_chars(text: &str, max_chars: usize) -> &str {
    if text.len() <= max_chars {
        return text;
    }
    let mut end = max_chars;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}
