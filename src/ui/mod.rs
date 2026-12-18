// SPDX-License-Identifier: Apache-2.0
//! Mod module for localcode.
pub mod animation;
pub mod button;
pub mod checkbox;
pub mod command_palette;
pub mod context_menu;
pub mod dialog;
pub mod dropdown;
pub mod file_dialog;
pub mod find_bar;
pub mod focus;
pub mod hit_test;
pub mod label;
pub mod layout;
pub mod list;
pub mod menu;
pub mod menubar;
pub mod notification;
pub mod progress;
pub mod scroll;
pub mod scrollbar;
pub mod settings_view;
pub mod split_pane;
pub mod statusbar;
pub mod tabs;
pub mod text_area;
pub mod text_input;
pub mod theme;
pub mod toolbar;
pub mod tooltip;
pub mod tree_view;
pub mod widget;

/// Public scaffold for the ui module.
#[derive(Debug, Default)]
pub struct Mod;

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_is_constructible() {
        let _ = super::Mod;
    }
}
