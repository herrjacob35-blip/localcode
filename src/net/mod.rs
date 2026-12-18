// SPDX-License-Identifier: Apache-2.0
//! Dependency-free loopback HTTP and streaming protocols.

pub mod chunked;
pub mod http;
pub mod limits;
pub mod loopback;
pub mod stream;
pub mod timeouts;
pub mod url;

pub use http::{HttpClient, HttpRequest, HttpResponse};
pub use url::Url;
