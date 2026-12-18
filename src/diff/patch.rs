// SPDX-License-Identifier: Apache-2.0
//! Hunk review and patch application.

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchDecision {
    Pending,
    Accepted,
    Rejected,
}

#[derive(Debug, Clone)]
pub struct Hunk {
    pub old_start: usize,
    pub old_lines: Vec<String>,
    pub new_lines: Vec<String>,
    pub decision: PatchDecision,
}

impl Hunk {
    pub fn apply(&self, source: &str) -> Result<String> {
        if self.decision == PatchDecision::Rejected {
            return Ok(source.to_owned());
        }
        if self.decision != PatchDecision::Accepted {
            return Err(Error::new("hunk has not been approved"));
        }
        let mut lines: Vec<String> = source.lines().map(str::to_owned).collect();
        let start = self.old_start.min(lines.len());
        if start + self.old_lines.len() > lines.len()
            && self.old_lines.iter().enumerate().any(|(index, line)| {
                lines
                    .get(start + index)
                    .is_none_or(|candidate| candidate != line)
            })
        {
            return Err(Error::new("hunk no longer matches the source"));
        }
        for index in 0..self.old_lines.len() {
            if lines.get(start + index) != self.old_lines.get(index) {
                return Err(Error::new("hunk no longer matches the source"));
            }
        }
        lines.splice(start..start + self.old_lines.len(), self.new_lines.clone());
        let mut output = lines.join("\n");
        if source.ends_with('\n') {
            output.push('\n');
        }
        Ok(output)
    }
}

pub fn apply_hunks(source: &str, hunks: &mut [Hunk]) -> Result<String> {
    let mut output = source.to_owned();
    for hunk in hunks {
        if hunk.decision == PatchDecision::Accepted {
            output = hunk.apply(&output)?;
        } else if hunk.decision == PatchDecision::Rejected {
            hunk.decision = PatchDecision::Rejected;
        }
    }
    Ok(output)
}
