// SPDX-License-Identifier: Apache-2.0
//! Debounced inline completion state.

use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Completion {
    pub enabled: bool,
    pub debounce: Duration,
    pub last_edit: Option<Instant>,
    pub suggestion: Option<String>,
}

impl Default for Completion {
    fn default() -> Self {
        Self {
            enabled: false,
            debounce: Duration::from_millis(350),
            last_edit: None,
            suggestion: None,
        }
    }
}

impl Completion {
    pub fn edit(&mut self) {
        self.last_edit = Some(Instant::now());
        self.suggestion = None;
    }
    pub fn ready(&self) -> bool {
        self.enabled
            && self
                .last_edit
                .is_some_and(|time| time.elapsed() >= self.debounce)
    }
}
