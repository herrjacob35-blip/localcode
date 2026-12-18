// SPDX-License-Identifier: Apache-2.0
//! Plain-text and bounded simple-regex search.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
}

pub fn find_all(text: &str, needle: &str, options: SearchOptions) -> Vec<(usize, usize)> {
    if needle.is_empty() || needle.len() > 4096 {
        return Vec::new();
    }
    let mut matches = Vec::new();
    let haystack = if options.case_sensitive {
        text.to_owned()
    } else {
        text.to_ascii_lowercase()
    };
    let needle = if options.case_sensitive {
        needle.to_owned()
    } else {
        needle.to_ascii_lowercase()
    };
    let mut start = 0;
    while let Some(relative) = haystack[start..].find(&needle) {
        let from = start + relative;
        let to = from + needle.len();
        if !options.whole_word || whole_word(text, from, to) {
            matches.push((from, to));
        }
        start = to.max(from + 1);
    }
    matches
}

fn whole_word(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start]
        .chars()
        .next_back()
        .is_none_or(|c| !c.is_alphanumeric() && c != '_');
    let after = text[end..]
        .chars()
        .next()
        .is_none_or(|c| !c.is_alphanumeric() && c != '_');
    before && after
}
