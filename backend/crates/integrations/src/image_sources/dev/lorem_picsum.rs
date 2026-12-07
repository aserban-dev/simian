//! Lorem Picsum `GET https://picsum.photos/v2/list` (story 11-5, dev only).
//!
//! Its image URLs always answer 302 to a signed `fastly.picsum.photos` URL, and the backend
//! client refuses redirects (ADR 0043), so the backend never downloads them. The adapter only
//! lists placeholders and builds sized `picsum.photos` URLs for dev clients that follow
//! redirects themselves (layout and skeleton testing).

use serde::Deserialize;
use simian_domain::systems::System;

use super::{DevParsed, Placeholder, non_blank};
use crate::http::OutboundRequest;
use crate::image_sources::{ParseError, is_https};

/// The placeholder list endpoint.
pub const API: &str = "https://picsum.photos/v2/list";
/// The register row's domain.
pub const DOMAIN: &str = "picsum.photos";
/// Records requested per page (the source allows up to 100).
pub const PAGE_SIZE: u32 = 30;
/// Largest width or height a sized URL may ask for.
pub const MAX_SIDE: u32 = 5000;

/// The request of list page `page` (1-based).
pub fn list_request(page: u32) -> OutboundRequest {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("page", &page.to_string())
        .append_pair("limit", &PAGE_SIZE.to_string())
        .finish();
    OutboundRequest::get(System::LoremPicsum, format!("{API}?{query}"))
}

/// `https://picsum.photos/id/{id}/{width}/{height}`, or `None` when the id is not a bare
/// number or a side is outside `1..=MAX_SIDE`.
pub fn sized_url(id: &str, width: u32, height: u32) -> Option<String> {
    let side = 1..=MAX_SIDE;
    if id.is_empty()
        || !id.bytes().all(|b| b.is_ascii_digit())
        || !side.contains(&width)
        || !side.contains(&height)
    {
        return None;
    }
    Some(format!("https://{DOMAIN}/id/{id}/{width}/{height}"))
}

#[derive(Deserialize)]
struct Record {
    id: String,
    #[serde(default)]
    author: Option<String>,
    #[serde(default)]
    url: Option<String>,
}

/// Parses a list page; each placeholder's `image_url` is sized `width` × `height`.
pub fn parse(body: &[u8], width: u32, height: u32) -> Result<DevParsed<Placeholder>, ParseError> {
    let raw: Vec<Box<serde_json::value::RawValue>> =
        serde_json::from_slice(body).map_err(|_| ParseError)?;
    let mut out = DevParsed::default();
    let recs: Vec<Record> = super::records(raw, &mut out.skipped_invalid);
    for rec in recs {
        let source_url = rec.url.filter(|u| is_https(u));
        let image_url = sized_url(&rec.id, width, height);
        let (Some(source_url), Some(image_url)) = (source_url, image_url) else {
            out.skipped_invalid += 1;
            continue;
        };
        out.items.push(Placeholder {
            source_id: format!("lorem_picsum:{}", rec.id),
            author: non_blank(rec.author),
            source_url,
            picsum_id: rec.id,
            image_url,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::policy::{check_url, policy};

    const LIST: &[u8] = include_bytes!("fixtures/lorem_picsum/list.json");
    const INVALID: &[u8] = include_bytes!("fixtures/lorem_picsum/invalid.json");

    #[test]
    fn story_11_5_ac1_requests_and_sized_urls_are_on_the_pinned_host() {
        let r = list_request(2);
        assert_eq!(r.system, System::LoremPicsum);
        assert_eq!(r.url, "https://picsum.photos/v2/list?page=2&limit=30");
        let p = policy(System::LoremPicsum);
        assert!(check_url(&p, DOMAIN, &r.url));
        let sized = sized_url("10", 300, 200).unwrap();
        assert_eq!(sized, "https://picsum.photos/id/10/300/200");
        assert!(check_url(&p, DOMAIN, &sized));
    }

    #[test]
    fn story_11_5_ac1_sized_url_rejects_bad_ids_and_sides() {
        for (id, w, h) in [
            ("", 300, 200),
            ("../x", 300, 200),
            ("1a", 300, 200),
            ("1", 0, 200),
            ("1", 300, MAX_SIDE + 1),
        ] {
            assert_eq!(sized_url(id, w, h), None, "{id} {w} {h}");
        }
    }

    #[test]
    fn story_11_5_ac1_parses_the_fixture_list() {
        let p = parse(LIST, 1200, 800).unwrap();
        assert_eq!(p.skipped_invalid, 0);
        assert_eq!(p.items.len(), 2);
        let first = &p.items[0];
        assert_eq!(first.source_id, "lorem_picsum:0");
        assert_eq!(first.author.as_deref(), Some("Example Author"));
        assert_eq!(first.source_url, "https://photos.example.org/works/0");
        assert_eq!(first.image_url, "https://picsum.photos/id/0/1200/800");
        assert_eq!(p.items[1].author, None);
    }

    #[test]
    fn story_11_5_ac1_bad_records_are_skipped_and_counted() {
        let p = parse(INVALID, 300, 300).unwrap();
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.skipped_invalid, 3);
    }

    #[test]
    fn story_11_5_ac1_bad_body_is_a_parse_error() {
        assert_eq!(parse(b"", 300, 300), Err(ParseError));
        assert_eq!(parse(br#"{"id":"0"}"#, 300, 300), Err(ParseError));
        let numeric_id = parse(
            br#"[{"id":0},{"id":"1","url":"https://photos.example.org/1"}]"#,
            300,
            300,
        )
        .unwrap();
        assert_eq!((numeric_id.items.len(), numeric_id.skipped_invalid), (1, 1));
    }
}
