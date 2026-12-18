// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Apache-2.0
//! Open-tab and cursor session metadata.

use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Session {
    pub open_paths: Vec<PathBuf>,
    pub active: Option<usize>,
}
