// SPDX-License-Identifier: Apache-2.0
//! Keyboard focus ring.

use super::widget::WidgetId;

/// Cyclic focus state for a fixed set of widget ids.
#[derive(Debug, Clone, Default)]
pub struct FocusManager {
    order: Vec<WidgetId>,
    current: Option<usize>,
}

impl FocusManager {
    pub fn new(order: Vec<WidgetId>) -> Self {
        let current = if order.is_empty() { None } else { Some(0) };
        Self { order, current }
    }
    pub fn focused(&self) -> Option<WidgetId> {
        self.current
            .and_then(|index| self.order.get(index).copied())
    }
    pub fn set(&mut self, id: WidgetId) -> bool {
        if let Some(index) = self.order.iter().position(|candidate| *candidate == id) {
            self.current = Some(index);
            true
        } else {
            false
        }
    }
    pub fn next(&mut self) {
        if let Some(index) = self.current {
            self.current = Some((index + 1) % self.order.len().max(1));
        }
    }
    pub fn previous(&mut self) {
        if let Some(index) = self.current {
            self.current = Some(if index == 0 {
                self.order.len().saturating_sub(1)
            } else {
                index - 1
            });
        }
    }
}
