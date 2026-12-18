// SPDX-License-Identifier: Apache-2.0
//! Menu item collection.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub label: String,
    pub command: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Menu {
    pub items: Vec<MenuItem>,
    pub selected: Option<usize>,
}

impl Menu {
    pub fn new(items: Vec<MenuItem>) -> Self {
        let selected = if items.is_empty() { None } else { Some(0) };
        Self { items, selected }
    }
}
