// SPDX-License-Identifier: Apache-2.0
//! Line and block comment toggling helpers.

pub fn toggle_line(text: &mut String, start_line: usize, end_line: usize, marker: &str) {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let end = end_line.saturating_add(1).min(lines.len());
    let start = start_line.min(end);
    if start == end {
        return;
    }
    let all_commented = lines[start..end]
        .iter()
        .all(|line| line.trim_start().starts_with(marker));
    for line in &mut lines[start..end] {
        if all_commented {
            if let Some(relative) = line.find(marker) {
                line.replace_range(relative..relative + marker.len(), "");
                if line
                    .as_bytes()
                    .get(relative)
                    .is_some_and(|byte| *byte == b' ')
                {
                    line.remove(relative);
                }
            }
        } else if !line.is_empty() {
            line.insert_str(0, marker);
        }
    }
    *text = lines.join("\n");
}
