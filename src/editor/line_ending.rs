// SPDX-License-Identifier: Apache-2.0
//! Line-ending detection and preservation.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LineEnding {
    #[default]
    Lf,
    CrLf,
    CrlfMixed,
}

pub fn detect(text: &str) -> LineEnding {
    let lf = text.as_bytes().iter().filter(|b| **b == b'\n').count();
    let crlf = text.as_bytes().windows(2).filter(|w| w == b"\r\n").count();
    match (lf, crlf) {
        (_, 0) if lf > 0 => LineEnding::Lf,
        (lf, crlf) if lf == crlf => LineEnding::CrLf,
        (0, 0) => LineEnding::Lf,
        _ => LineEnding::CrlfMixed,
    }
}
