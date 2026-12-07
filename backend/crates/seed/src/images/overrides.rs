//! `data/image-overrides.csv`: `product_id,url` rows that replace a product's primary image
//! with a file the owner chose. Validated in full before any outbound call: the product
//! exists, the URL is `https`, and its host lies within an `Approved` image-source domain.

use std::collections::{BTreeMap, HashSet};

use simian_domain::systems::System;
use simian_integrations::image_sources::system_for_url;
use uuid::Uuid;

use super::ImagesError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Override {
    pub url: String,
    pub system: System,
}

/// Parses `csv` (a `product_id,url` header, then one row per line; blank lines and `#`
/// comments are ignored).
pub fn parse(
    csv: &str,
    products: &HashSet<Uuid>,
    domains: &[(System, String)],
) -> Result<BTreeMap<Uuid, Override>, ImagesError> {
    let mut lines = csv
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    if lines.next() != Some("product_id,url") {
        return Err(ImagesError::OverrideInvalid);
    }
    let mut out = BTreeMap::new();
    for line in lines {
        let (id, url) = line.split_once(',').ok_or(ImagesError::OverrideInvalid)?;
        let id = Uuid::parse_str(id.trim()).map_err(|_| ImagesError::OverrideInvalid)?;
        let url = url.trim();
        let system = system_for_url(url, domains).ok_or(ImagesError::OverrideInvalid)?;
        if !products.contains(&id) || out.contains_key(&id) {
            return Err(ImagesError::OverrideInvalid);
        }
        out.insert(
            id,
            Override {
                url: url.to_owned(),
                system,
            },
        );
    }
    Ok(out)
}
