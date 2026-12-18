// SPDX-License-Identifier: Apache-2.0
//! Optional Language Server Protocol client.

pub mod capabilities;
pub mod client;
pub mod diagnostics;
pub mod features;
pub mod jsonrpc;
pub mod transport;

pub use client::LspClient;
