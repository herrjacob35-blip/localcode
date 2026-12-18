// SPDX-License-Identifier: Apache-2.0
//! Small frame-based UI animation state.

use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct Animation {
    started: Instant,
    duration: Duration,
}

impl Animation {
    pub fn new(duration: Duration) -> Self {
        Self {
            started: Instant::now(),
            duration,
        }
    }
    pub fn progress(&self) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }
        (self.started.elapsed().as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0)
    }
    pub fn is_finished(&self) -> bool {
        self.progress() >= 1.0
    }
    pub fn restart(&mut self) {
        self.started = Instant::now();
    }
}
