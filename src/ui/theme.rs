// SPDX-License-Identifier: Apache-2.0
//! Built-in and user-theme-ready color roles.

use crate::gfx::color::Color;

/// Semantic UI colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub background: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub danger: Color,
    pub border: Color,
}

impl Theme {
    pub const fn dark() -> Self {
        Self {
            background: Color::rgb(24, 26, 31),
            surface: Color::rgb(38, 42, 49),
            surface_hover: Color::rgb(48, 54, 64),
            text: Color::rgb(220, 224, 232),
            muted: Color::rgb(150, 158, 170),
            accent: Color::rgb(92, 150, 220),
            danger: Color::rgb(220, 92, 92),
            border: Color::rgb(68, 74, 84),
        }
    }
    pub const fn light() -> Self {
        Self {
            background: Color::rgb(248, 248, 250),
            surface: Color::rgb(232, 234, 238),
            surface_hover: Color::rgb(220, 224, 230),
            text: Color::rgb(28, 30, 34),
            muted: Color::rgb(95, 102, 112),
            accent: Color::rgb(40, 110, 190),
            danger: Color::rgb(180, 40, 40),
            border: Color::rgb(180, 184, 192),
        }
    }
    pub const fn high_contrast() -> Self {
        Self {
            background: Color::BLACK,
            surface: Color::rgb(16, 16, 16),
            surface_hover: Color::rgb(48, 48, 48),
            text: Color::WHITE,
            muted: Color::rgb(230, 230, 230),
            accent: Color::rgb(0, 220, 255),
            danger: Color::rgb(255, 80, 80),
            border: Color::WHITE,
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}
