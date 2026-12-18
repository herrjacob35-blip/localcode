// SPDX-License-Identifier: Apache-2.0
//! Platform-neutral key-action mapping.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    MoveLeft,
    MoveRight,
    MoveUp,
    MoveDown,
    InsertTab,
    InsertText,
    Backspace,
    Delete,
    Undo,
    Redo,
    SelectAll,
    Save,
    Find,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Keymap;

impl Keymap {
    pub fn action(code: u32, pressed: bool, control: bool) -> Option<EditorAction> {
        if !pressed {
            return None;
        }
        if control {
            return match code {
                122 => Some(EditorAction::Undo),
                121 => Some(EditorAction::Redo),
                97 => Some(EditorAction::SelectAll),
                115 => Some(EditorAction::Save),
                102 => Some(EditorAction::Find),
                _ => None,
            };
        }
        match code {
            37 => Some(EditorAction::MoveLeft),
            39 => Some(EditorAction::MoveRight),
            38 => Some(EditorAction::MoveUp),
            40 => Some(EditorAction::MoveDown),
            8 => Some(EditorAction::Backspace),
            46 => Some(EditorAction::Delete),
            9 => Some(EditorAction::InsertTab),
            _ => Some(EditorAction::InsertText),
        }
    }
}
