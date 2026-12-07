//! Request builders and response parsers of the image sources `pixabay` and `openverse`
//! (story 11-3, FR-58, FR-60). Nothing here sends a request: the seed sends each one through
//! [`crate::http::OutboundClient`]. Hosts come only from the source register; Unsplash and any
//! other host without an `Approved` row is refused.

#[cfg(feature = "dev-sources")]
pub mod dev;
pub mod openverse;
pub mod pixabay;

use simian_domain::systems::System;
use url::Url;

use crate::http::register;

/// The image-source systems whose files the seed may download, in order.
pub const SOURCE_SYSTEMS: [System; 2] = [System::Pixabay, System::Openverse];

/// One usable image found by a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// Stable id within its source, such as `pixabay:195893`; names the cache entries.
    pub source_id: String,
    /// Register system name: `pixabay` or `openverse`.
    pub source: &'static str,
    pub license: String,
    pub creator: Option<String>,
    /// `https` landing page of the work.
    pub source_url: String,
    /// `https` file URL, on a host of `download_system`.
    pub download_url: String,
    pub download_system: System,
    pub alt: String,
}

/// What a parser kept and why it dropped the rest (counts only, C-9).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Parsed {
    pub candidates: Vec<Candidate>,
    pub skipped_offhost: usize,
    pub skipped_license: usize,
    pub skipped_invalid: usize,
}

/// The parser could not read the response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("image source response not understood")]
pub struct ParseError;

/// `(system, domain)` of every image-source row of the register that is `Approved`.
pub fn approved_domains() -> Vec<(System, String)> {
    domains_from(register::embedded())
}

pub fn domains_from(rows: &[register::Row]) -> Vec<(System, String)> {
    SOURCE_SYSTEMS
        .iter()
        .filter_map(|&s| {
            register::find(rows, s.name())
                .filter(|r| r.approved())
                .map(|r| (s, r.domain.clone()))
        })
        .collect()
}

/// The approved image-source system whose domain contains the host of `url`, if the URL is
/// `https`, has no userinfo or port, and its host is not Unsplash.
pub fn system_for_url(url: &str, domains: &[(System, String)]) -> Option<System> {
    let url = Url::parse(url).ok()?;
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return None;
    }
    let url::Host::Domain(host) = url.host()? else {
        return None;
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if crate::http::policy::within(&host, "unsplash.com") {
        return None;
    }
    domains
        .iter()
        .find(|(_, d)| crate::http::policy::within(&host, d))
        .map(|(s, _)| *s)
}

pub fn domains_from_slice(system: System, domain: &str) -> Vec<(System, String)> {
    vec![(system, domain.to_owned())]
}

/// `https` and nothing else: the only check a landing page needs (the CHECK in migration 0006).
pub fn is_https(url: &str) -> bool {
    Url::parse(url).is_ok_and(|u| u.scheme() == "https" && u.host().is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn domains() -> Vec<(System, String)> {
        vec![
            (System::Pixabay, "pixabay.com".to_owned()),
            (System::Openverse, "openverse.org".to_owned()),
        ]
    }

    #[test]
    fn host_must_be_on_an_approved_row_and_never_unsplash() {
        let d = domains();
        assert_eq!(
            system_for_url("https://cdn.pixabay.com/photo/a.jpg", &d),
            Some(System::Pixabay)
        );
        assert_eq!(system_for_url("https://images.unsplash.com/a", &d), None);
        assert_eq!(system_for_url("https://live.staticflickr.com/a", &d), None);
        assert_eq!(system_for_url("http://cdn.pixabay.com/a.jpg", &d), None);
        assert_eq!(system_for_url("https://evilpixabay.com/a.jpg", &d), None);
    }

    /// Story 11-5 AC-1: the dev adapters exist only under `dev-sources`.
    #[test]
    fn story_11_5_ac1_dev_module_is_cfg_gated() {
        let src = include_str!("mod.rs");
        let decl = src
            .lines()
            .position(|l| l.trim() == "pub mod dev;")
            .expect("the dev module is declared");
        let lines: Vec<&str> = src.lines().collect();
        assert!(decl > 0, "the dev module declaration has no attribute");
        assert_eq!(lines[decl - 1].trim(), r#"#[cfg(feature = "dev-sources")]"#);
    }
}
