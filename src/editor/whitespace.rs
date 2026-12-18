// SPDX-License-Identifier: Apache-2.0
//! Whitespace cleanup helpers.

pub fn trim_trailing(text: &mut String) {
    let mut output: Vec<&str> = text.split('\n').collect();
    for line in &mut output {
        *line = line.trim_end_matches([' ', '\t']);
    }
    *text = output.join("\n");
}

pub fn ensure_final_newline(text: &mut String) {
    if !text.ends_with('\n') {
        text.push('\n');
    }
}
