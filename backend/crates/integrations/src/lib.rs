//! Adapters for external systems, implementing `simian_domain` ports (AD-1, C-5).
//! Every outbound call goes through [`http::OutboundClient`] (AD-16, ADR 0043).

pub mod http;
