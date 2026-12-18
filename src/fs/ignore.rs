// SPDX-License-Identifier: Apache-2.0
//! Minimal `.gitignore`-style matching.

use super::glob;

#[derive(Debug, Clone, Default)]
pub struct IgnoreRules {
    rules: Vec<(bool, String)>,
}

impl IgnoreRules {
    pub fn parse(text: &str) -> Self {
        let mut rules = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let negated = line.starts_with('!');
            let pattern = line.trim_start_matches('!');
            rules.push((negated, pattern.trim_end_matches('/').to_owned()));
        }
        Self { rules }
    }
    pub fn ignored(&self, relative_path: &str) -> bool {
        let mut ignored = false;
        for (negated, pattern) in &self.rules {
            let matches = glob::matches(pattern, relative_path)
                || (!pattern.contains('/')
                    && relative_path
                        .split('/')
                        .any(|part| glob::matches(pattern, part)));
            if matches {
                ignored = !*negated;
            }
        }
        ignored
    }
}
