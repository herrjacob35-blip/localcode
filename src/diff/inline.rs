// SPDX-License-Identifier: Apache-2.0
//! Intra-line character diff.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineOp {
    Equal,
    Delete,
    Insert,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlinePart {
    pub op: InlineOp,
    pub text: String,
}

pub fn inline_diff(old: &str, new: &str) -> Vec<InlinePart> {
    let old: Vec<char> = old.chars().collect();
    let new: Vec<char> = new.chars().collect();
    if old.len() * new.len() > 1_000_000 {
        return vec![
            InlinePart {
                op: InlineOp::Delete,
                text: old.iter().collect(),
            },
            InlinePart {
                op: InlineOp::Insert,
                text: new.iter().collect(),
            },
        ];
    }
    let mut dp = vec![vec![0_u32; new.len() + 1]; old.len() + 1];
    for i in 1..=old.len() {
        for j in 1..=new.len() {
            dp[i][j] = if old[i - 1] == new[j - 1] {
                dp[i - 1][j - 1] + 1
            } else {
                dp[i - 1][j].max(dp[i][j - 1])
            };
        }
    }
    let mut operations = Vec::new();
    let mut i = old.len();
    let mut j = new.len();
    let mut text = Vec::new();
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && old[i - 1] == new[j - 1] {
            text.push((InlineOp::Equal, old[i - 1]));
            i -= 1;
            j -= 1;
        } else if j > 0 && (i == 0 || dp[i][j - 1] >= dp[i - 1][j]) {
            text.push((InlineOp::Insert, new[j - 1]));
            j -= 1;
        } else {
            text.push((InlineOp::Delete, old[i - 1]));
            i -= 1;
        }
    }
    text.reverse();
    let mut index = 0;
    while index < text.len() {
        let op = text[index].0;
        let mut value = String::new();
        while index < text.len() && text[index].0 == op {
            value.push(text[index].1);
            index += 1;
        }
        operations.push(InlinePart { op, text: value });
    }
    operations
}
