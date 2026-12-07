//! Request builders and response parsers of the dev-only sources `dummyjson`, `fakestoreapi`
//! and `lorem_picsum` (story 11-5, FR-58.AC-7, FR-62.AC-2, FR-65.AC-2). This module exists
//! only under the `dev-sources` feature, which no public build enables (the gate test
//! `tests/dev_sources_gate.rs`). Nothing here sends a request: every call is an
//! [`crate::http::OutboundRequest`] for [`crate::http::OutboundClient`] (C-12, C-B6). Their
//! records and images are for development only and are never written to R2, the database
//! or the repo.

pub mod dummyjson;
pub mod fakestoreapi;
pub mod lorem_picsum;

use serde::Deserialize;
use serde_json::value::RawValue;
use url::Url;

use crate::http::policy::within;

/// One product record of a dev catalogue source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevProduct {
    /// Stable id within its source, such as `dummyjson:1`.
    pub source_id: String,
    /// Register system name: `dummyjson` or `fakestoreapi`.
    pub source: &'static str,
    pub title: String,
    /// `None` when missing or blank (C-7).
    pub description: Option<String>,
    /// `None` when missing or blank (C-7).
    pub category: Option<String>,
    /// The source's price, which both sources state in US dollars, as integer USD minor units
    /// (two decimals), parsed without floats. Never an `*_eur_minor` amount (C-6).
    pub price_usd_minor: i64,
    /// `https` image URLs on the source's domain, carried as URLs only (never downloaded).
    pub image_urls: Vec<String>,
}

/// One placeholder image of Lorem Picsum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placeholder {
    /// Stable id, such as `lorem_picsum:0`.
    pub source_id: String,
    /// `None` when missing or blank (C-7).
    pub author: Option<String>,
    /// `https` landing page of the original work.
    pub source_url: String,
    /// The bare numeric Lorem Picsum id, used by [`lorem_picsum::sized_url`].
    pub picsum_id: String,
    /// `https://picsum.photos/id/{id}/{w}/{h}` at the requested size.
    pub image_url: String,
}

/// What a parser kept and how many records it dropped (counts only, C-9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevParsed<T> {
    pub items: Vec<T>,
    /// Records skipped for a blank title, a bad price or a bad URL.
    pub skipped_invalid: usize,
    /// The source's total record count, when its response states one.
    pub total: Option<u64>,
}

impl<T> Default for DevParsed<T> {
    fn default() -> Self {
        DevParsed {
            items: Vec::new(),
            skipped_invalid: 0,
            total: None,
        }
    }
}

/// A JSON price kept as its raw text, so it is never read as a float (C-6).
#[derive(Deserialize)]
#[serde(transparent)]
pub(crate) struct RawPrice(Box<RawValue>);

impl RawPrice {
    pub(crate) fn minor(&self) -> Option<i64> {
        parse_price_minor(self.0.get())
    }
}

/// A non-negative decimal JSON number with at most two decimals (`12`, `9.9`, `9.99`) as
/// integer minor units. A sign, exponent, third decimal, string or overflow is `None`.
pub fn parse_price_minor(text: &str) -> Option<i64> {
    let (whole, frac) = match text.split_once('.') {
        Some((w, f)) => (w, f),
        None => (text, ""),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || (text.contains('.') && !digits(frac)) || frac.len() > 2 {
        return None;
    }
    if whole.len() > 1 && whole.starts_with('0') {
        return None;
    }
    let whole: i64 = whole.parse().ok()?;
    let cents: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    whole.checked_mul(100)?.checked_add(cents)
}

/// Deserializes each record on its own: a record of the wrong shape (missing or mistyped
/// `id`, a non-string field) is counted in `skipped` instead of failing the whole page.
pub(crate) fn records<T: serde::de::DeserializeOwned>(
    raw: Vec<Box<RawValue>>,
    skipped: &mut usize,
) -> Vec<T> {
    raw.into_iter()
        .filter_map(|r| {
            let rec = serde_json::from_str(r.get()).ok();
            if rec.is_none() {
                *skipped += 1;
            }
            rec
        })
        .collect()
}

/// Trimmed text, or `None` when missing or blank (C-7).
pub(crate) fn non_blank(text: Option<String>) -> Option<String> {
    text.map(|t| t.trim().to_owned()).filter(|t| !t.is_empty())
}

/// An `https` URL with no userinfo or port whose host is `domain` or one of its subdomains.
pub(crate) fn https_within(url: &str, domain: &str) -> bool {
    let Ok(url) = Url::parse(url) else {
        return false;
    };
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return false;
    }
    let Some(url::Host::Domain(host)) = url.host() else {
        return false;
    };
    within(&host.trim_end_matches('.').to_ascii_lowercase(), domain)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_11_5_ac1_price_is_parsed_as_integer_minor_units() {
        assert_eq!(parse_price_minor("12"), Some(1200));
        assert_eq!(parse_price_minor("9.9"), Some(990));
        assert_eq!(parse_price_minor("9.99"), Some(999));
        assert_eq!(parse_price_minor("0.5"), Some(50));
        assert_eq!(parse_price_minor("0"), Some(0));
        for bad in [
            "-1", "9.999", "1e3", "\"9.99\"", "null", "", ".5", "5.", "01", "+1",
        ] {
            assert_eq!(parse_price_minor(bad), None, "{bad}");
        }
        assert_eq!(parse_price_minor("92233720368547758070"), None);
    }

    #[test]
    fn story_11_5_ac1_urls_must_be_https_on_the_domain() {
        assert!(https_within(
            "https://cdn.dummyjson.com/a.webp",
            "dummyjson.com"
        ));
        assert!(https_within("https://dummyjson.com/a", "dummyjson.com"));
        assert!(!https_within("http://cdn.dummyjson.com/a", "dummyjson.com"));
        assert!(!https_within(
            "https://evildummyjson.com/a",
            "dummyjson.com"
        ));
        assert!(!https_within(
            "https://dummyjson.com:444/a",
            "dummyjson.com"
        ));
        assert!(!https_within("https://u@dummyjson.com/a", "dummyjson.com"));
        assert!(!https_within("not a url", "dummyjson.com"));
    }
}
