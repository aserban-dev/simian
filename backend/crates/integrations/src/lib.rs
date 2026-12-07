//! Adapters for external systems, implementing `simian_domain` ports (AD-1, C-5).
//! Every outbound call goes through [`http::OutboundClient`] (AD-16, ADR 0043).

pub mod appcheck;
pub mod firebase;
pub mod geocoding;
pub mod http;
pub mod image_sources;
pub mod r2;
