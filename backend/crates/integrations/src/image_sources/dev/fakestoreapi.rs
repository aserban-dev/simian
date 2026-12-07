//! FakeStoreAPI `GET https://fakestoreapi.com/products` (story 11-5, dev only). Each record
//! has one image URL, carried as a URL only.

use serde::Deserialize;
use simian_domain::systems::System;

use super::{DevParsed, DevProduct, RawPrice, https_within, non_blank};
use crate::http::OutboundRequest;
use crate::image_sources::ParseError;

/// The product list endpoint (the whole list, about 20 records).
pub const API: &str = "https://fakestoreapi.com/products";
/// The register row's domain; image URLs must be on it.
pub const DOMAIN: &str = "fakestoreapi.com";

/// The request of the whole product list.
pub fn list_request() -> OutboundRequest {
    OutboundRequest::get(System::Fakestoreapi, API)
}

#[derive(Deserialize)]
struct Record {
    id: u64,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    category: Option<String>,
    #[serde(default)]
    price: Option<RawPrice>,
    #[serde(default)]
    image: Option<String>,
}

pub fn parse(body: &[u8]) -> Result<DevParsed<DevProduct>, ParseError> {
    let raw: Vec<Box<serde_json::value::RawValue>> =
        serde_json::from_slice(body).map_err(|_| ParseError)?;
    let mut out = DevParsed::default();
    let recs: Vec<Record> = super::records(raw, &mut out.skipped_invalid);
    for rec in recs {
        let title = non_blank(rec.title);
        let price = rec.price.as_ref().and_then(RawPrice::minor);
        let image = rec.image.filter(|u| https_within(u, DOMAIN));
        let (Some(title), Some(price_usd_minor), Some(image)) = (title, price, image) else {
            out.skipped_invalid += 1;
            continue;
        };
        out.items.push(DevProduct {
            source_id: format!("fakestoreapi:{}", rec.id),
            source: "fakestoreapi",
            title,
            description: non_blank(rec.description),
            category: non_blank(rec.category),
            price_usd_minor,
            image_urls: vec![image],
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::policy::{check_url, policy};

    const LIST: &[u8] = include_bytes!("fixtures/fakestoreapi/products.json");
    const INVALID: &[u8] = include_bytes!("fixtures/fakestoreapi/invalid.json");

    #[test]
    fn story_11_5_ac1_request_is_on_the_pinned_host() {
        let r = list_request();
        assert_eq!(r.system, System::Fakestoreapi);
        assert_eq!(r.url, "https://fakestoreapi.com/products");
        assert!(check_url(&policy(System::Fakestoreapi), DOMAIN, &r.url));
    }

    #[test]
    fn story_11_5_ac1_parses_the_fixture_list() {
        let p = parse(LIST).unwrap();
        assert_eq!(p.skipped_invalid, 0);
        assert_eq!(p.total, None);
        assert_eq!(p.items.len(), 2);
        let first = &p.items[0];
        assert_eq!(first.source_id, "fakestoreapi:1");
        assert_eq!(first.title, "Canvas Day Backpack");
        assert_eq!(first.category.as_deref(), Some("bags"));
        assert_eq!(first.price_usd_minor, 2995);
        assert_eq!(
            first.image_urls,
            vec!["https://fakestoreapi.com/img/backpack-1.jpg".to_owned()]
        );
        assert_eq!(p.items[1].price_usd_minor, 1000);
        assert_eq!(p.items[1].category, None);
    }

    #[test]
    fn story_11_5_ac1_bad_records_are_skipped_and_counted() {
        let p = parse(INVALID).unwrap();
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.skipped_invalid, 4);
    }

    #[test]
    fn story_11_5_ac1_bad_body_is_a_parse_error() {
        assert_eq!(parse(b"<html>"), Err(ParseError));
        assert_eq!(parse(br#"{"products":[]}"#), Err(ParseError));
        let no_id = parse(br#"[{"title":"no id"}]"#).unwrap();
        assert_eq!((no_id.items.len(), no_id.skipped_invalid), (0, 1));
    }
}
