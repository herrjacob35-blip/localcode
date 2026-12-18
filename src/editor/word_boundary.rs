// SPDX-License-Identifier: Apache-2.0
//! Unicode-ish word navigation helpers.

pub fn is_word(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

pub fn previous_word(text: &str, offset: usize) -> usize {
    let offset = offset.min(text.len());
    let mut chars: Vec<(usize, char)> = text[..offset].char_indices().collect();
    while let Some(&(_, character)) = chars.last() {
        if is_word(character) {
            chars.pop();
        } else {
            break;
        }
    }
    while let Some(&(index, character)) = chars.last() {
        if is_word(character) {
            break;
        }
        chars.pop();
        let _ = index;
    }
    chars.last().map_or(0, |(index, _)| *index)
}

pub fn next_word(text: &str, offset: usize) -> usize {
    let offset = offset.min(text.len());
    let mut saw_word = false;
    for (index, character) in text[offset..].char_indices() {
        if is_word(character) {
            saw_word = true;
        } else if saw_word {
            return offset + index;
        }
    }
    text.len()
}
