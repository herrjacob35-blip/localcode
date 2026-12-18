// SPDX-License-Identifier: Apache-2.0
//! Incremental per-line syntax highlighter.

use super::language::Language;
use super::state::LexState;
use super::token::{Span, TokenKind};

#[derive(Debug, Clone)]
pub struct Highlighter {
    language: Language,
    states: Vec<LexState>,
}

impl Highlighter {
    pub fn new(language: Language) -> Self {
        Self {
            language,
            states: vec![LexState::Normal],
        }
    }
    pub fn set_language(&mut self, language: Language) {
        self.language = language;
        self.states.clear();
        self.states.push(LexState::Normal);
    }
    pub fn highlight_line(&mut self, line: &str, index: usize) -> Vec<Span> {
        if index >= self.states.len() {
            self.states.resize(index + 1, LexState::Normal);
        }
        let start_state = if index == 0 {
            LexState::Normal
        } else {
            self.states[index - 1]
        };
        let (spans, end_state) = lex(self.language, line, start_state);
        self.states[index] = end_state;
        spans
    }
    pub fn rehighlight(&mut self, text: &str) -> Vec<Vec<Span>> {
        self.states.clear();
        self.states
            .resize(text.lines().count().max(1), LexState::Normal);
        let mut all = Vec::new();
        for (index, line) in text.split('\n').enumerate() {
            all.push(self.highlight_line(line, index));
        }
        all
    }
    pub fn states(&self) -> &[LexState] {
        &self.states
    }
}

fn lex(language: Language, line: &str, start: LexState) -> (Vec<Span>, LexState) {
    match language {
        Language::Markdown => super::lang_markdown::lex(line, start),
        Language::Plain => super::lang_plain::lex(line, start),
        Language::Json => super::lang_json::lex(line, start),
        Language::Toml => super::lang_toml::lex(line, start),
        Language::Yaml => super::lang_yaml::lex(line, start),
        Language::Shell => super::lang_shell::lex(line, start),
        Language::Python => super::lang_python::lex(line, start),
        Language::C => super::lang_c::lex(line, start),
        Language::Rust => super::lang_rust::lex(line, start),
    }
}

pub fn lex_words(
    line: &str,
    state: LexState,
    keywords: &[&str],
    types: &[&str],
    line_comment: Option<&str>,
    block_comment: bool,
) -> (Vec<Span>, LexState) {
    let mut spans = Vec::new();
    let mut index = 0;
    let chars: Vec<char> = line.chars().collect();
    let mut state = state;
    while index < chars.len() {
        if state == LexState::BlockComment {
            let end = find_pair(&chars, index, '*', '/');
            let span_end = end.map_or(chars.len(), |value| value + 2);
            spans.push(Span {
                start: index,
                end: span_end,
                kind: TokenKind::Comment,
            });
            index = span_end;
            state = LexState::Normal;
            continue;
        }
        if matches!(state, LexState::DoubleQuoted | LexState::SingleQuoted) {
            let quote = if state == LexState::DoubleQuoted {
                '"'
            } else {
                '\''
            };
            let mut end = index;
            while end < chars.len() {
                if chars[end] == quote {
                    end += 1;
                    break;
                }
                if chars[end] == '\\' && end + 1 < chars.len() {
                    end += 2;
                } else {
                    end += 1;
                }
            }
            spans.push(Span {
                start: index,
                end,
                kind: TokenKind::String,
            });
            index = end;
            state = LexState::Normal;
            continue;
        }
        if line_comment.is_some_and(|comment| {
            chars[index..]
                .iter()
                .collect::<String>()
                .starts_with(comment)
        }) {
            spans.push(Span {
                start: index,
                end: chars.len(),
                kind: TokenKind::Comment,
            });
            break;
        }
        if block_comment && chars[index..].iter().collect::<String>().starts_with("/*") {
            let end = find_pair(&chars, index + 2, '*', '/');
            let span_end = end.map_or(chars.len(), |value| value + 2);
            spans.push(Span {
                start: index,
                end: span_end,
                kind: TokenKind::Comment,
            });
            if end.is_none() {
                state = LexState::BlockComment;
            }
            index = span_end;
            continue;
        }
        if chars[index] == '"' {
            let mut end = index + 1;
            while end < chars.len() {
                if chars[end] == '"' {
                    end += 1;
                    break;
                }
                end += 1;
            }
            let ended = end < chars.len() || chars.get(end - 1).copied() == Some('"');
            spans.push(Span {
                start: index,
                end,
                kind: TokenKind::String,
            });
            if !ended {
                state = LexState::DoubleQuoted;
            }
            index = end;
            continue;
        }
        if chars[index].is_ascii_alphanumeric() || chars[index] == '_' {
            let start = index;
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric()
                    || chars[index] == '_'
                    || chars[index] == ':')
            {
                index += 1;
            }
            let word: String = chars[start..index].iter().collect();
            let kind = if keywords.contains(&word.as_str()) {
                TokenKind::Keyword
            } else if types.contains(&word.as_str()) {
                TokenKind::Type
            } else {
                TokenKind::Identifier
            };
            spans.push(Span {
                start,
                end: index,
                kind,
            });
            continue;
        }
        if chars[index].is_ascii_digit() {
            let start = index;
            while index < chars.len()
                && (chars[index].is_ascii_digit()
                    || matches!(chars[index], 'x' | 'b' | 'o' | 'a'..='f' | 'A'..='F' | '_' | '.'))
            {
                index += 1;
            }
            spans.push(Span {
                start,
                end: index,
                kind: TokenKind::Number,
            });
            continue;
        }
        let kind = if matches!(
            chars[index],
            '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' | ':'
        ) {
            TokenKind::Punctuation
        } else if matches!(
            chars[index],
            '+' | '-' | '*' | '/' | '=' | '!' | '<' | '>' | '&' | '|'
        ) {
            TokenKind::Operator
        } else {
            TokenKind::Plain
        };
        spans.push(Span {
            start: index,
            end: index + 1,
            kind,
        });
        index += 1;
    }
    (spans, state)
}

fn find_pair(chars: &[char], start: usize, first: char, second: char) -> Option<usize> {
    chars
        .windows(2)
        .enumerate()
        .skip(start)
        .find_map(|(index, pair)| {
            if pair[0] == first && pair[1] == second {
                Some(index)
            } else {
                None
            }
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn rust_keywords_and_comments_are_tokenized() {
        let mut highlighter = super::Highlighter::new(super::super::language::Language::Rust);
        let spans = highlighter.highlight_line("fn main() { // comment", 0);
        assert!(spans
            .iter()
            .any(|span| span.kind == super::super::token::TokenKind::Keyword));
        assert!(spans
            .iter()
            .any(|span| span.kind == super::super::token::TokenKind::Comment));
    }

    #[test]
    fn block_comment_state_continues_to_next_line() {
        let mut highlighter = super::Highlighter::new(super::super::language::Language::Rust);
        let first = highlighter.highlight_line("/* start", 0);
        assert!(first
            .iter()
            .any(|span| span.kind == super::super::token::TokenKind::Comment));
        assert_eq!(highlighter.states()[0], super::LexState::BlockComment);
        let second = highlighter.highlight_line("end */ fn", 1);
        assert!(second
            .iter()
            .any(|span| span.kind == super::super::token::TokenKind::Comment));
    }

    #[test]
    fn rehighlight_returns_one_span_set_per_line() {
        let mut highlighter = super::Highlighter::new(super::super::language::Language::Python);
        let lines = highlighter.rehighlight("def main():\n    return True");
        assert_eq!(lines.len(), 2);
    }
}
