// SPDX-License-Identifier: Apache-2.0
//! Bounded line diff with Myers-style edit scripts.

use crate::error::{Error, Result};

pub const MAX_DIFF_LINES: usize = 100_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffOp {
    Equal,
    Delete,
    Insert,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffLine {
    pub op: DiffOp,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

/// Computes a Myers-style shortest edit script for two line arrays.
///
/// The implementation uses the frontier/trace of a Myers LCS search and
/// reverses its chosen path. Input is bounded to avoid pathological memory.
pub fn diff_lines(old: &str, new: &str) -> Result<Vec<DiffLine>> {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();
    if old_lines.len() > MAX_DIFF_LINES || new_lines.len() > MAX_DIFF_LINES {
        return Err(Error::new("diff exceeds the line limit"));
    }
    let n = old_lines.len();
    let m = new_lines.len();
    let max = n.saturating_add(m);
    let offset = max as isize + 1;
    let mut v = vec![0_isize; 2 * max + 3];
    let mut trace: Vec<Vec<isize>> = Vec::new();
    v[(offset) as usize] = 0;
    let mut found = false;
    for distance in 0..=max {
        let d = distance as isize;
        for diagonal in (-d)..=d {
            if diagonal & 1 != d & 1 {
                continue;
            }
            let k_index = (offset + diagonal) as usize;
            let mut x = if diagonal == -d
                || (diagonal != d
                    && v[(offset + diagonal - 1) as usize] < v[(offset + diagonal + 1) as usize])
            {
                v[(offset + diagonal + 1) as usize]
            } else {
                v[(offset + diagonal - 1) as usize] + 1
            };
            let mut y = x - diagonal;
            while x >= 0
                && y >= 0
                && (x as usize) < n
                && (y as usize) < m
                && old_lines[x as usize] == new_lines[y as usize]
            {
                x += 1;
                y += 1;
            }
            v[k_index] = x;
            if x >= n as isize && y >= m as isize {
                found = true;
                break;
            }
        }
        trace.push(v.clone());
        if found {
            break;
        }
    }

    let mut operations = Vec::new();
    let mut x = n as isize;
    let mut y = m as isize;
    for distance in (0..trace.len()).rev() {
        let diagonal = x - y;
        let prev_k = if diagonal == -(distance as isize)
            || (diagonal != distance as isize
                && v[(offset + diagonal - 1) as usize] < v[(offset + diagonal + 1) as usize])
        {
            diagonal + 1
        } else {
            diagonal - 1
        };
        let prev_x = if distance > 0 {
            trace[distance - 1][(offset + prev_k) as usize]
        } else {
            0
        };
        let prev_y = prev_x - prev_k;
        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            operations.push(DiffLine {
                op: DiffOp::Equal,
                old_line: Some(x as usize),
                new_line: Some(y as usize),
                text: old_lines[x as usize].to_owned(),
            });
        }
        if distance == 0 {
            break;
        }
        if x == prev_x {
            y -= 1;
            operations.push(DiffLine {
                op: DiffOp::Insert,
                old_line: None,
                new_line: Some(y as usize),
                text: new_lines[y as usize].to_owned(),
            });
        } else {
            x -= 1;
            operations.push(DiffLine {
                op: DiffOp::Delete,
                old_line: Some(x as usize),
                new_line: None,
                text: old_lines[x as usize].to_owned(),
            });
        }
        v.copy_from_slice(&trace[distance - 1]);
    }
    operations.reverse();
    Ok(operations)
}
