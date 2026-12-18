// SPDX-License-Identifier: Apache-2.0
//! Local model metadata and capability detection.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub streaming: bool,
}
