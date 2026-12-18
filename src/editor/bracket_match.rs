// SPDX-License-Identifier: Apache-2.0
//! Lexical bracket matching with bounded nesting.

pub fn matching_bracket(text: &str, offset: usize) -> Option<usize> {
    let character = text.chars().nth(offset)?;
    if matches!(character, '(' | '[' | '{') {
        let open = character;
        let close = match open {
            '(' => ')',
            '[' => ']',
            _ => '}',
        };
        let mut depth = 0;
        for (index, candidate) in text.chars().enumerate().skip(offset) {
            if candidate == open {
                depth += 1;
            }
            if candidate == close {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
        }
    } else if matches!(character, ')' | ']' | '}') {
        let close = character;
        let open = match close {
            ')' => '(',
            ']' => '[',
            _ => '{',
        };
        let mut depth = 0;
        let chars: Vec<(usize, char)> = text.chars().take(offset + 1).enumerate().collect();
        for (index, candidate) in chars.into_iter().rev() {
            if candidate == close {
                depth += 1;
            }
            if candidate == open {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
        }
    }
    None
}
