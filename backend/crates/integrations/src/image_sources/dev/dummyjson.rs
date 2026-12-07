//! DummyJSON `GET https://dummyjson.com/products` (story 11-5, dev only). Images are on
//! `cdn.dummyjson.com`, off the `api` pin, so they are carried as URLs only (FR-58.AC-7).

use serde::Deserialize;
use simian_domain::systems::System;

use super::{DevParsed, DevProduct, RawPrice, https_within, non_blank};
use crate::http::OutboundRequest;
use crate::image_sources::ParseError;

/// The product list endpoint.
pub const API: &str = "https://dummyjson.com/products";
/// The register row's domain; image URLs must be on it.
pub const DOMAIN: &str = "dummyjson.com";
/// Records requested per page.
pub const PAGE_SIZE: u32 = 30;

/// The request of the page starting at record `skip`, selecting only the parsed fields.
pub fn page_request(skip: u32) -> OutboundRequest {
    let query = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("limit", &PAGE_SIZE.to_string())
        .append_pair("skip", &skip.to_string())
        .append_pair("select", "title,description,category,price,images")
        .finish();
    OutboundRequest::get(System::Dummyjson, format!("{API}?{query}"))
}

#[derive(Deserialize)]
struct Response {
    products: Vec<Box<serde_json::value::RawValue>>,
    #[serde(default)]
    total: Option<u64>,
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
    images: Vec<String>,
}

pub fn parse(body: &[u8]) -> Result<DevParsed<DevProduct>, ParseError> {
    let r: Response = serde_json::from_slice(body).map_err(|_| ParseError)?;
    let mut out = DevParsed {
        total: r.total,
        ..DevParsed::default()
    };
    let recs: Vec<Record> = super::records(r.products, &mut out.skipped_invalid);
    for rec in recs {
        let title = non_blank(rec.title);
        let price = rec.price.as_ref().and_then(RawPrice::minor);
        let images_ok = rec.images.iter().all(|u| https_within(u, DOMAIN));
        let (Some(title), Some(price_usd_minor), true) = (title, price, images_ok) else {
            out.skipped_invalid += 1;
            continue;
        };
        out.items.push(DevProduct {
            source_id: format!("dummyjson:{}", rec.id),
            source: "dummyjson",
            title,
            description: non_blank(rec.description),
            category: non_blank(rec.category),
            price_usd_minor,
            image_urls: rec.images,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::policy::{check_url, policy};

    const PAGE: &[u8] = include_bytes!("fixtures/dummyjson/products.json");
    const INVALID: &[u8] = include_bytes!("fixtures/dummyjson/invalid.json");

    #[test]
    fn story_11_5_ac1_request_is_on_the_pinned_host() {
        let r = page_request(30);
        assert_eq!(r.system, System::Dummyjson);
        assert_eq!(r.method, crate::http::Method::GET);
        assert!(
            r.url
                .starts_with("https://dummyjson.com/products?limit=30&skip=30")
        );
        assert!(check_url(&policy(System::Dummyjson), DOMAIN, &r.url));
    }

    #[test]
    fn story_11_5_ac1_parses_the_fixture_page() {
        let p = parse(PAGE).unwrap();
        assert_eq!(p.total, Some(194));
        assert_eq!(p.skipped_invalid, 0);
        assert_eq!(p.items.len(), 2);
        let first = &p.items[0];
        assert_eq!(first.source_id, "dummyjson:1");
        assert_eq!(first.title, "Plain Ceramic Mug");
        assert_eq!(first.category.as_deref(), Some("kitchen-accessories"));
        assert_eq!(first.price_usd_minor, 999);
        assert_eq!(first.image_urls.len(), 2);
        let second = &p.items[1];
        assert_eq!(second.price_usd_minor, 1450);
        assert_eq!(second.description, None);
        assert!(second.image_urls.is_empty());
    }

    #[test]
    fn story_11_5_ac1_bad_records_are_skipped_and_counted() {
        let p = parse(INVALID).unwrap();
        assert_eq!(p.items.len(), 1);
        assert_eq!(p.skipped_invalid, 5);
    }

    #[test]
    fn story_11_5_ac1_bad_body_is_a_parse_error() {
        assert_eq!(parse(b"not json"), Err(ParseError));
        assert_eq!(parse(b"[]"), Err(ParseError));
        assert_eq!(parse(br#"{"products":{}}"#), Err(ParseError));
    }
}
