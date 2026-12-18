// SPDX-License-Identifier: Apache-2.0
//! UTF-8 and lossless-binary file encoding state.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Encoding {
    #[default]
    Utf8,
    Binary,
}

pub fn detect(bytes: &[u8]) -> Encoding {
    if std::str::from_utf8(bytes).is_ok() {
        Encoding::Utf8
    } else {
        Encoding::Binary
    }
}
