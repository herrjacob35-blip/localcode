// SPDX-License-Identifier: Apache-2.0
//! Small `*`, `?`, and character-class glob subset.

pub fn matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let mut rows = vec![vec![false; text.len() + 1]; pattern.len() + 1];
    rows[0][0] = true;
    for pattern_index in 1..=pattern.len() {
        if pattern[pattern_index - 1] == '*' {
            rows[pattern_index][0] = rows[pattern_index - 1][0];
        }
        for text_index in 1..=text.len() {
            match pattern[pattern_index - 1] {
                '*' => {
                    rows[pattern_index][text_index] =
                        rows[pattern_index - 1][text_index] || rows[pattern_index][text_index - 1]
                }
                '?' => rows[pattern_index][text_index] = rows[pattern_index - 1][text_index - 1],
                character => {
                    rows[pattern_index][text_index] =
                        rows[pattern_index - 1][text_index - 1] && character == text[text_index - 1]
                }
            }
        }
    }
    rows[pattern.len()][text.len()]
}
