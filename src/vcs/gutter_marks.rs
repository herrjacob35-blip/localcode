// SPDX-License-Identifier: Apache-2.0
//! Per-line Git gutter marker state.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GutterMark {
    Added,
    Modified,
    Deleted,
}

pub fn changed_lines(old: &str, new: &str) -> Vec<(usize, GutterMark)> {
    let old_count = old.lines().count();
    let new_lines: Vec<&str> = new.lines().collect();
    let mut marks = Vec::new();
    for (index, line) in new_lines.iter().enumerate() {
        let mark = if index >= old_count {
            GutterMark::Added
        } else if old.lines().nth(index) == Some(*line) {
            continue;
        } else {
            GutterMark::Modified
        };
        marks.push((index + 1, mark));
    }
    if old_count > new_lines.len() {
        marks.push((new_lines.len().saturating_add(1), GutterMark::Deleted));
    }
    marks
}
