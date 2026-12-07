//! Pixabay `GET https://pixabay.com/api/` (story 11-3). Files come from `largeImageURL`.

use serde::Deserialize;
use simian_domain::systems::System;

use super::{Candidate, ParseError, Parsed, domains_from_slice, is_https};
use crate::http::OutboundRequest;

/// The search endpoint.
pub const API: &str = "https://pixabay.com/api/";
pub const LICENSE: &str = "Pixabay Content License";
/// Hits requested per call; the free tier allows up to 200.
pub const PER_PAGE: u32 = 60;

/// The search request. `key` is a secret: the URL is never logged (C-9).
pub fn search_request(key: &str, query: &str, page: u32) -> OutboundRequest {
    let query_string = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("key", key)
        .append_pair("q", query)
        .append_pair("image_type", "photo")
        .append_pair("safesearch", "true")
        .append_pair("per_page", &PER_PAGE.to_string())
        .append_pair("page", &page.to_string())
        .finish();
    OutboundRequest::get(System::Pixabay, format!("{API}?{query_string}"))
}

/// The cache key of a search: never contains the API key.
pub fn cache_key(query: &str, page: u32) -> String {
    format!("pixabay|{query}|{page}")
}

#[derive(Deserialize)]
struct Response {
    hits: Vec<Hit>,
}

#[derive(Deserialize)]
struct Hit {
    id: u64,
    #[serde(rename = "pageURL")]
    page_url: String,
    #[serde(default)]
    user: String,
    #[serde(rename = "largeImageURL")]
    large_image_url: String,
    #[serde(default)]
    tags: String,
}

pub fn parse(body: &[u8], query: &str) -> Result<Parsed, ParseError> {
    let r: Response = serde_json::from_slice(body).map_err(|_| ParseError)?;
    let domains = domains_from_slice(System::Pixabay, "pixabay.com");
    let mut out = Parsed::default();
    for h in r.hits {
        if !is_https(&h.page_url) {
            out.skipped_invalid += 1;
            continue;
        }
        match super::system_for_url(&h.large_image_url, &domains) {
            Some(System::Pixabay) => {}
            _ => {
                out.skipped_offhost += 1;
                continue;
            }
        }
        let creator = Some(h.user.trim().to_owned()).filter(|u| !u.is_empty());
        let alt = Some(h.tags.trim().to_owned())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| query.to_owned());
        out.candidates.push(Candidate {
            source_id: format!("pixabay:{}", h.id),
            source: "pixabay",
            license: LICENSE.to_owned(),
            creator,
            source_url: h.page_url,
            download_url: h.large_image_url,
            download_system: System::Pixabay,
            alt,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hits_and_skips_off_host_files() {
        let body = br#"{"hits":[
          {"id":1,"pageURL":"https://pixabay.com/photos/x-1/","user":"ann","largeImageURL":"https://cdn.pixabay.com/photo/1.jpg","tags":"shirt, white"},
          {"id":2,"pageURL":"https://pixabay.com/photos/y-2/","user":"","largeImageURL":"https://images.unsplash.com/2.jpg","tags":""}]}"#;
        let p = parse(body, "white shirt").unwrap();
        assert_eq!(p.candidates.len(), 1);
        assert_eq!(p.skipped_offhost, 1);
        assert_eq!(p.candidates[0].creator.as_deref(), Some("ann"));
        assert_eq!(p.candidates[0].alt, "shirt, white");
        assert!(parse(b"nope", "q").is_err());
    }

    #[test]
    fn request_goes_to_the_api_host_and_cache_key_hides_the_key() {
        let r = search_request("secret", "white shirt", 1);
        assert!(
            r.url
                .starts_with("https://pixabay.com/api/?key=secret&q=white+shirt")
        );
        assert!(!cache_key("white shirt", 1).contains("secret"));
    }
}
