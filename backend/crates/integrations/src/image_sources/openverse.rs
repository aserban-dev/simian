//! Openverse `GET https://api.openverse.org/v1/images/` (story 11-3): gap filler, `cc0` and
//! `pdm` results only, re-checked per result. A result whose file host has no `Approved`
//! register row (flickr, Unsplash, …) is skipped and counted.

use serde::Deserialize;
use simian_domain::systems::System;

use super::{Candidate, ParseError, Parsed, is_https, system_for_url};
use crate::http::{HeaderName, HeaderValue, OutboundRequest};

/// The search endpoint.
pub const API: &str = "https://api.openverse.org/v1/images/";
pub const PAGE_SIZE: u32 = 20;

/// The search request; `token` is an optional OAuth bearer token (S-2).
pub fn search_request(token: Option<&str>, query: &str, page: u32) -> OutboundRequest {
    let query_string = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("q", query)
        .append_pair("license", "cc0,pdm")
        .append_pair("page_size", &PAGE_SIZE.to_string())
        .append_pair("page", &page.to_string())
        .finish();
    let mut req = OutboundRequest::get(System::Openverse, format!("{API}?{query_string}"));
    if let Some(value) = token.and_then(|t| HeaderValue::from_str(&format!("Bearer {t}")).ok()) {
        req = req.header(HeaderName::from_static("authorization"), value);
    }
    req
}

pub fn cache_key(query: &str, page: u32) -> String {
    format!("openverse|{query}|{page}")
}

#[derive(Deserialize)]
struct Response {
    results: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    id: String,
    url: String,
    license: String,
    #[serde(default)]
    creator: Option<String>,
    foreign_landing_url: String,
    #[serde(default)]
    title: Option<String>,
}

/// `domains` are the approved image-source rows (see [`super::approved_domains`]).
pub fn parse(body: &[u8], query: &str, domains: &[(System, String)]) -> Result<Parsed, ParseError> {
    let r: Response = serde_json::from_slice(body).map_err(|_| ParseError)?;
    let mut out = Parsed::default();
    for item in r.results {
        let license = item.license.to_ascii_lowercase();
        if license != "cc0" && license != "pdm" {
            out.skipped_license += 1;
            continue;
        }
        let Some(system) = system_for_url(&item.url, domains) else {
            out.skipped_offhost += 1;
            continue;
        };
        if !is_https(&item.foreign_landing_url) {
            out.skipped_invalid += 1;
            continue;
        }
        let creator = item
            .creator
            .map(|c| c.trim().to_owned())
            .filter(|c| !c.is_empty());
        let alt = item
            .title
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| query.to_owned());
        out.candidates.push(Candidate {
            source_id: format!("openverse:{}", item.id),
            source: "openverse",
            license: license.to_ascii_uppercase(),
            creator,
            source_url: item.foreign_landing_url,
            download_url: item.url,
            download_system: system,
            alt,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_11_3_ac3_skips_by_licence_off_register_host_and_unsplash() {
        let domains = vec![(System::Openverse, "openverse.org".to_owned())];
        let body = br#"{"results":[
          {"id":"a","url":"https://api.openverse.org/v1/images/a/thumb/","license":"cc0","creator":"Bo","foreign_landing_url":"https://openverse.org/image/a","title":"A shirt"},
          {"id":"b","url":"https://api.openverse.org/v1/images/b/thumb/","license":"by","creator":"Bo","foreign_landing_url":"https://openverse.org/image/b"},
          {"id":"c","url":"https://live.staticflickr.com/c.jpg","license":"cc0","foreign_landing_url":"https://flickr.com/c"},
          {"id":"d","url":"https://images.unsplash.com/d.jpg","license":"pdm","foreign_landing_url":"https://unsplash.com/d"}]}"#;
        let p = parse(body, "shirt", &domains).unwrap();
        assert_eq!(p.candidates.len(), 1);
        assert_eq!(p.candidates[0].license, "CC0");
        assert_eq!(p.skipped_license, 1);
        assert_eq!(p.skipped_offhost, 2);
    }
}
