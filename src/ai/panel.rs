// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: Apache-2.0
//! AI chat panel state.

use super::cancel::CancelToken;
use super::session::AiSession;

#[derive(Debug, Clone, Default)]
pub struct Panel {
    pub session: AiSession,
    pub draft: String,
    pub streaming: bool,
    pub selected_model: Option<String>,
    pub cancel: CancelToken,
}
