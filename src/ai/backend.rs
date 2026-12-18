// SPDX-License-Identifier: Apache-2.0
//! Local model backend trait and health state.

use crate::error::Result;

use super::cancel::CancelToken;
use super::models::ModelInfo;

pub trait LocalBackend {
    fn name(&self) -> &str;
    fn health(&mut self) -> Result<bool>;
    fn list_models(&mut self) -> Result<Vec<ModelInfo>>;
    fn chat(
        &mut self,
        model: &str,
        prompt: &str,
        cancel: &CancelToken,
        on_chunk: &mut dyn FnMut(&str),
    ) -> Result<String>;
}
