// SPDX-License-Identifier: Apache-2.0
//! Dependency-free bounded JSON types and operations.

pub mod parser;
pub mod pointer;
pub mod value;
pub mod writer;

pub use parser::{parse, Parser};
pub use value::Value;
pub use writer::write;
