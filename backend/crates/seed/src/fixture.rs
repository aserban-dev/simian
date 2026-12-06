//! The committed fixture catalogue (`backend/data/fixtures/catalogue.json`), its validation
//! and the UUID v5 ids derived from each entry's seed key.

use std::collections::HashSet;

use serde::Deserialize;
use sha1::{Digest, Sha1};
use simian_store::catalogue::{CatalogueSeed, CategorySeed, ImageRow, ProductSeed};
use uuid::{Builder, Uuid};

/// The fixture, embedded at build time so the binary needs no working directory.
pub const FIXTURE_JSON: &str = include_str!("../../../data/fixtures/catalogue.json");

/// Namespace of every seed id. Changing it changes every seeded id.
pub const NAMESPACE: Uuid = Uuid::from_u128(0x5d3c2f7e_9a41_4b8e_8c16_0f2b7a6e4d93);

/// RFC 4122 v5 id of `name` in [`NAMESPACE`], built from the SHA-1 digest.
pub fn v5(name: &str) -> Uuid {
    let mut hasher = Sha1::new();
    hasher.update(NAMESPACE.as_bytes());
    hasher.update(name.as_bytes());
    let digest = hasher.finalize();
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    Builder::from_sha1_bytes(bytes).into_uuid()
}

pub fn category_id(key: &str) -> Uuid {
    v5(&format!("category:{key}"))
}

pub fn product_id(key: &str) -> Uuid {
    v5(&format!("product:{key}"))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fixture {
    categories: Vec<Category>,
    products: Vec<Product>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Category {
    /// JSON field `slug`: a field named `key` trips the gitleaks `generic-api-key` rule (ADR 0024).
    #[serde(rename = "slug")]
    key: String,
    sort_order: i32,
    name: Names,
    image: Option<Image>,
    #[serde(default)]
    subcategories: Vec<Subcategory>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Subcategory {
    /// JSON field `slug`: a field named `key` trips the gitleaks `generic-api-key` rule (ADR 0024).
    #[serde(rename = "slug")]
    key: String,
    sort_order: i32,
    name: Names,
    image: Option<Image>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Names {
    en: String,
    es: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Image {
    thumbnail: String,
    detail: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Product {
    /// JSON field `slug`: a field named `key` trips the gitleaks `generic-api-key` rule (ADR 0024).
    #[serde(rename = "slug")]
    key: String,
    category: String,
    sort_order: i32,
    price_eur_minor: i64,
    original_price_eur_minor: Option<i64>,
    rating_average: Option<f64>,
    rating_count: i32,
    text: Texts,
    images: Vec<Image>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Texts {
    en: Text,
    es: Text,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Text {
    title: String,
    description: String,
}

/// Why the fixture is unusable. Carries only a stable code (C-B6) and the offending key.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FixtureError {
    #[error("fixture is not valid JSON for the expected shape")]
    Parse,
    #[error("fixture entry {0} is invalid")]
    Invalid(String),
}

impl FixtureError {
    pub fn code(&self) -> &'static str {
        match self {
            FixtureError::Parse => "fixture_parse",
            FixtureError::Invalid(_) => "fixture_invalid",
        }
    }
}

/// A relative CDN path: non-empty, no scheme (no `:`), query or fragment, not absolute,
/// and no empty, `.` or `..` segment.
pub fn is_relative_path(p: &str) -> bool {
    !p.is_empty()
        && !p.contains([':', '?', '#', '\\'])
        && !p.starts_with('/')
        && p.split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// A seed key: non-empty and without surrounding whitespace, since it names the row's id.
fn key_ok(k: &str) -> bool {
    !k.is_empty() && k.trim() == k
}

fn image(key: &str, i: &Image) -> Result<ImageRow, FixtureError> {
    if !is_relative_path(&i.thumbnail) || !is_relative_path(&i.detail) {
        return Err(FixtureError::Invalid(key.to_owned()));
    }
    Ok(ImageRow {
        thumbnail_path: i.thumbnail.clone(),
        detail_path: i.detail.clone(),
    })
}

fn names_ok(n: &Names) -> bool {
    !n.en.trim().is_empty() && !n.es.trim().is_empty()
}

fn text_ok(t: &Text) -> bool {
    !t.title.trim().is_empty() && !t.description.trim().is_empty()
}

/// Parses and validates the embedded fixture.
pub fn load() -> Result<CatalogueSeed, FixtureError> {
    parse(FIXTURE_JSON)
}

/// The fixture has exactly this many top-level categories (AC-1).
const TOP_LEVEL_CATEGORIES: usize = 8;

/// Parses and validates a fixture: 8 top-level categories, unique keys, two category levels,
/// products only in subcategories and with at least one image, complete `en` and `es` text,
/// relative image paths, and the table CHECKs of `0003_catalogue.sql`.
pub fn parse(json: &str) -> Result<CatalogueSeed, FixtureError> {
    let fixture: Fixture = serde_json::from_str(json).map_err(|_| FixtureError::Parse)?;
    if fixture.categories.len() != TOP_LEVEL_CATEGORIES {
        return Err(FixtureError::Invalid("categories".to_owned()));
    }
    let mut keys = HashSet::new();
    let mut leaf_keys = HashSet::new();
    let mut seed = CatalogueSeed::default();
    for c in &fixture.categories {
        if !key_ok(&c.key)
            || !keys.insert(c.key.clone())
            || !names_ok(&c.name)
            || c.subcategories.is_empty()
        {
            return Err(FixtureError::Invalid(c.key.clone()));
        }
        let id = category_id(&c.key);
        seed.categories.push(CategorySeed {
            id,
            parent_id: None,
            sort_order: c.sort_order,
            name_en: c.name.en.clone(),
            name_es: c.name.es.clone(),
            image: c.image.as_ref().map(|i| image(&c.key, i)).transpose()?,
        });
        for s in &c.subcategories {
            if !key_ok(&s.key) || !keys.insert(s.key.clone()) || !names_ok(&s.name) {
                return Err(FixtureError::Invalid(s.key.clone()));
            }
            leaf_keys.insert(s.key.clone());
            seed.categories.push(CategorySeed {
                id: category_id(&s.key),
                parent_id: Some(id),
                sort_order: s.sort_order,
                name_en: s.name.en.clone(),
                name_es: s.name.es.clone(),
                image: s.image.as_ref().map(|i| image(&s.key, i)).transpose()?,
            });
        }
    }
    let mut product_keys = HashSet::new();
    for p in &fixture.products {
        let invalid = || FixtureError::Invalid(p.key.clone());
        if !key_ok(&p.key)
            || !product_keys.insert(p.key.clone())
            || !leaf_keys.contains(&p.category)
            || p.images.is_empty()
            || !text_ok(&p.text.en)
            || !text_ok(&p.text.es)
            || p.price_eur_minor < 0
            || p.rating_count < 0
            || p.original_price_eur_minor
                .is_some_and(|o| o <= p.price_eur_minor)
            || (p.rating_count == 0) != p.rating_average.is_none()
            || p.rating_average.is_some_and(|r| !(1.0..=5.0).contains(&r))
        {
            return Err(invalid());
        }
        seed.products.push(ProductSeed {
            id: product_id(&p.key),
            category_id: category_id(&p.category),
            sort_order: p.sort_order,
            price_eur_minor: p.price_eur_minor,
            original_price_eur_minor: p.original_price_eur_minor,
            rating_average: p.rating_average,
            rating_count: p.rating_count,
            title_en: p.text.en.title.clone(),
            description_en: p.text.en.description.clone(),
            title_es: p.text.es.title.clone(),
            description_es: p.text.es.description.clone(),
            images: p
                .images
                .iter()
                .map(|i| image(&p.key, i))
                .collect::<Result<_, _>>()?,
        });
    }
    Ok(seed)
}
