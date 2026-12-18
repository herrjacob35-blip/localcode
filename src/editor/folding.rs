// SPDX-License-Identifier: Apache-2.0
//! Indentation-based fold region calculation.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fold {
    pub start_line: usize,
    pub end_line: usize,
}

pub fn indentation_folds(text: &str) -> Vec<Fold> {
    let mut folds = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for (line_number, line) in text.split('\n').enumerate() {
        let indent = line.len() - line.trim_start().len();
        while let Some(&(parent_indent, start)) = stack.last() {
            if indent <= parent_indent {
                if line_number > start + 1 {
                    folds.push(Fold {
                        start_line: start,
                        end_line: line_number - 1,
                    });
                }
                stack.pop();
            } else {
                break;
            }
        }
        if indent > 0 || !line.trim().is_empty() {
            stack.push((indent, line_number));
        }
    }
    for &(indent, start) in stack.iter().rev() {
        let _ = indent;
        let end = text.lines().count().saturating_sub(1);
        if end > start {
            folds.push(Fold {
                start_line: start,
                end_line: end,
            });
        }
    }
    folds
}
