//! `data/image-overrides.csv`: `product_id,url,license,creator,source_url` rows that replace a
//! product's primary image with a file the owner chose. The owner states the work's
//! attribution; nothing is guessed from the host (C-7, FR-60.AC-4). Validated in full before
//! any outbound call: the product exists, `url` is `https` on an `Approved` image-source
//! domain, `license` is not empty, `creator` may be empty, and `source_url` (the work's
//! landing page) is `https`. Fields cannot contain commas.

use std::collections::{BTreeMap, HashSet};

use simian_domain::systems::System;
use simian_integrations::image_sources::{is_https, system_for_url};
use uuid::Uuid;

use super::ImagesError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Override {
    /// The file to download.
    pub url: String,
    pub system: System,
    pub license: String,
    pub creator: Option<String>,
    /// `https` landing page of the work.
    pub source_url: String,
}

pub const HEADER: &str = "product_id,url,license,creator,source_url";

/// Parses `csv` (the [`HEADER`] line, then one row per line; blank lines and `#` comments
/// are ignored).
pub fn parse(
    csv: &str,
    products: &HashSet<Uuid>,
    domains: &[(System, String)],
) -> Result<BTreeMap<Uuid, Override>, ImagesError> {
    let mut lines = csv
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    if lines.next() != Some(HEADER) {
        return Err(ImagesError::OverrideInvalid);
    }
    let mut out = BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split(',').map(str::trim).collect();
        let [id, url, license, creator, source_url] = fields[..] else {
            return Err(ImagesError::OverrideInvalid);
        };
        let id = Uuid::parse_str(id).map_err(|_| ImagesError::OverrideInvalid)?;
        let system = system_for_url(url, domains).ok_or(ImagesError::OverrideInvalid)?;
        if license.is_empty()
            || !is_https(source_url)
            || !products.contains(&id)
            || out.contains_key(&id)
        {
            return Err(ImagesError::OverrideInvalid);
        }
        out.insert(
            id,
            Override {
                url: url.to_owned(),
                system,
                license: license.to_owned(),
                creator: Some(creator.to_owned()).filter(|c| !c.is_empty()),
                source_url: source_url.to_owned(),
            },
        );
    }
    Ok(out)
}
