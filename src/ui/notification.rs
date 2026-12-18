// SPDX-License-Identifier: Apache-2.0
//! Non-blocking toast notification.

use crate::gfx::geometry::Rect;

#[derive(Debug, Clone)]
pub struct Notification {
    pub title: String,
    pub message: String,
    pub bounds: Rect,
    pub dismissible: bool,
}

impl Notification {
    pub fn new(title: impl Into<String>, message: impl Into<String>, bounds: Rect) -> Self {
        Self {
            title: title.into(),
            message: message.into(),
            bounds,
            dismissible: true,
        }
    }
}
