//! Deterministic, brand-free catalogue generator (story 11-1, FR-58). Pure: no I/O, no clock,
//! no network. Titles are attribute + material + item + variant in `en` and `es`; a product's
//! data depends only on its UUID v5 id and the embedded templates.

mod price;
mod rng;

use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use simian_store::catalogue::{CatalogueSeed, CategorySeed, ProductSeed};

use crate::fixture::{category_id, product_id};
use rng::Rng;

pub const TEMPLATES_JSON: &str = include_str!("../../../../data/templates/catalogue.json");
pub const BLOCKLIST_TXT: &str = include_str!("../../../../data/brand-blocklist/brands.txt");

/// Allowed product total (FR-58).
pub const MIN_PRODUCTS: usize = 2_000;
pub const MAX_PRODUCTS: usize = 5_000;
const TOP_LEVEL_CATEGORIES: usize = 8;
const EXCLUDED_SLUGS: [&str; 3] = ["groceries", "vehicle", "motorcycle"];
const FOOD_WORDS: [&str; 14] = [
    "food",
    "foods",
    "grocery",
    "groceries",
    "fruit",
    "vegetable",
    "meat",
    "snack",
    "beverage",
    "drink",
    "comida",
    "alimentos",
    "bebidas",
    "supermercado",
];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GenerateError {
    #[error("generator input is invalid: {0}")]
    Invalid(String),
}

impl GenerateError {
    pub fn code(&self) -> &'static str {
        "generate_invalid"
    }
}

fn invalid<T>(what: impl Into<String>) -> Result<T, GenerateError> {
    Err(GenerateError::Invalid(what.into()))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Templates {
    categories: Vec<Cat>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Cat {
    slug: String,
    sort_order: i32,
    name: Names,
    subcategories: Vec<Sub>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Names {
    en: String,
    es: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sub {
    slug: String,
    sort_order: i32,
    name: Names,
    band: Band,
    count: usize,
    items: Vec<Item>,
    materials: Vec<Names>,
    attributes: Vec<Attr>,
    variants: Vec<Names>,
    descriptions: Vec<Names>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Band {
    min_eur_minor: i64,
    max_eur_minor: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Item {
    en: String,
    es: String,
    /// Spanish grammatical gender: `m` or `f`.
    g: String,
    /// Spanish plural.
    pl: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Attr {
    en: String,
    /// Masculine singular, feminine singular, masculine plural, feminine plural.
    es: Vec<String>,
}

/// Lower-cased alphanumeric words of `text`.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whole-word, case-insensitive brand matcher; multi-word brands match as a phrase.
pub struct Blocklist(HashMap<String, Vec<Vec<String>>>);

impl Blocklist {
    pub fn parse(text: &str) -> Self {
        let mut map: HashMap<String, Vec<Vec<String>>> = HashMap::new();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let w = words(line);
            if let Some(first) = w.first().cloned() {
                map.entry(first).or_default().push(w);
            }
        }
        Blocklist(map)
    }

    pub fn matches(&self, text: &str) -> bool {
        let w = words(text);
        w.iter().enumerate().any(|(i, first)| {
            self.0
                .get(first)
                .is_some_and(|brands| brands.iter().any(|b| w[i..].starts_with(b)))
        })
    }
}

fn has_excluded_word(text: &str) -> bool {
    words(text)
        .iter()
        .any(|w| FOOD_WORDS.contains(&w.as_str()) || EXCLUDED_SLUGS.contains(&w.as_str()))
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

fn fill(template: &str, pairs: &[(&str, &str)]) -> String {
    let mut out = template.to_owned();
    for (k, v) in pairs {
        out = out.replace(k, v);
    }
    out
}

/// Every text of a subcategory's template, with its label, for validation.
fn sub_texts(s: &Sub) -> Vec<(String, &str)> {
    let mut v: Vec<(String, &str)> = vec![
        (format!("{} name en", s.slug), &s.name.en),
        (format!("{} name es", s.slug), &s.name.es),
    ];
    for (n, i) in s.items.iter().enumerate() {
        v.push((format!("{} item {n} en", s.slug), &i.en));
        v.push((format!("{} item {n} es", s.slug), &i.es));
    }
    for (n, m) in s.materials.iter().enumerate() {
        v.push((format!("{} material {n} en", s.slug), &m.en));
        v.push((format!("{} material {n} es", s.slug), &m.es));
    }
    for (n, a) in s.attributes.iter().enumerate() {
        v.push((format!("{} attribute {n} en", s.slug), &a.en));
        for f in &a.es {
            v.push((format!("{} attribute {n} es", s.slug), f));
        }
    }
    for (n, x) in s.variants.iter().enumerate() {
        v.push((format!("{} variant {n} en", s.slug), &x.en));
        v.push((format!("{} variant {n} es", s.slug), &x.es));
    }
    for (n, d) in s.descriptions.iter().enumerate() {
        v.push((format!("{} description {n} en", s.slug), &d.en));
        v.push((format!("{} description {n} es", s.slug), &d.es));
    }
    v
}

fn validate(t: &Templates, blocklist: &Blocklist) -> Result<usize, GenerateError> {
    if t.categories.len() != TOP_LEVEL_CATEGORIES {
        return invalid("categories");
    }
    let mut slugs = HashSet::new();
    let mut total = 0usize;
    for c in &t.categories {
        if c.slug.trim() != c.slug
            || c.slug.is_empty()
            || !slugs.insert(c.slug.clone())
            || c.subcategories.is_empty()
        {
            return invalid(c.slug.clone());
        }
        let mut checks = vec![
            (format!("{} name en", c.slug), c.name.en.as_str()),
            (format!("{} name es", c.slug), c.name.es.as_str()),
            (c.slug.clone(), c.slug.as_str()),
        ];
        for s in &c.subcategories {
            checks.push((s.slug.clone(), s.slug.as_str()));
        }
        for (label, text) in &checks {
            if text.trim().is_empty() || has_excluded_word(text) {
                return invalid(format!("excluded category {label}"));
            }
            if EXCLUDED_SLUGS.iter().any(|x| text.contains(x)) {
                return invalid(format!("excluded category {label}"));
            }
        }
        for s in &c.subcategories {
            if !slugs.insert(s.slug.clone()) || s.slug.trim() != s.slug || s.slug.is_empty() {
                return invalid(s.slug.clone());
            }
            let b = &s.band;
            if b.min_eur_minor < 149 || b.max_eur_minor - b.min_eur_minor < 300 {
                return invalid(format!("{} price band", s.slug));
            }
            if s.items.is_empty()
                || s.materials.is_empty()
                || s.attributes.is_empty()
                || s.variants.is_empty()
                || s.descriptions.is_empty()
                || s.count == 0
            {
                return invalid(format!("{} pools", s.slug));
            }
            if s.items.iter().any(|i| i.g != "m" && i.g != "f")
                || s.attributes.iter().any(|a| a.es.len() != 4)
            {
                return invalid(format!("{} grammar", s.slug));
            }
            let item_words: HashSet<String> = s.items.iter().flat_map(|i| words(&i.en)).collect();
            if s.attributes
                .iter()
                .any(|a| words(&a.en).iter().any(|w| item_words.contains(w)))
            {
                return invalid(format!("{} attribute repeats an item word", s.slug));
            }
            for (label, text) in sub_texts(s) {
                if text.trim().is_empty() {
                    return invalid(label);
                }
                if has_excluded_word(text) {
                    return invalid(format!("excluded word in {label}"));
                }
                if blocklist.matches(text) {
                    return invalid(format!("brand in {label}"));
                }
            }
            total += s.count;
        }
    }
    if !(MIN_PRODUCTS..=MAX_PRODUCTS).contains(&total) {
        return invalid(format!("total {total}"));
    }
    Ok(total)
}

fn product(
    s: &Sub,
    cat_id: uuid::Uuid,
    n: usize,
    blocklist: &Blocklist,
) -> Result<ProductSeed, GenerateError> {
    let id = product_id(&format!("{}-{n:04}", s.slug));
    let mut rng = Rng::from_id(&id);
    let item = &s.items[rng.below(s.items.len())];
    let material = &s.materials[rng.below(s.materials.len())];
    let attr = &s.attributes[rng.below(s.attributes.len())];
    let variant = &s.variants[rng.below(s.variants.len())];
    let desc = &s.descriptions[rng.below(s.descriptions.len())];
    let form = usize::from(item.g == "f") + 2 * usize::from(item.pl);
    let attr_es = &attr.es[form];

    let title_en = format!(
        "{} {} {}, {}",
        upper_first(&attr.en),
        material.en,
        item.en,
        variant.en
    );
    let title_es = format!(
        "{} {} de {}, {}",
        upper_first(&item.es),
        attr_es,
        material.es,
        variant.es
    );
    let description_en = fill(
        &desc.en,
        &[
            ("{Attr}", &upper_first(&attr.en)),
            ("{attr}", &attr.en),
            ("{Item}", &upper_first(&item.en)),
            ("{item}", &item.en),
            ("{material}", &material.en),
            ("{variant}", &variant.en),
        ],
    );
    let description_es = fill(
        &desc.es,
        &[
            ("{Attr}", &upper_first(attr_es)),
            ("{attr}", attr_es),
            ("{Item}", &upper_first(&item.es)),
            ("{item}", &item.es),
            ("{material}", &material.es),
            ("{variant}", &variant.es),
        ],
    );
    for text in [&title_en, &title_es, &description_en, &description_es] {
        if blocklist.matches(text) {
            return invalid(format!("brand in product {}-{n:04}", s.slug));
        }
    }
    let price = price::price(&mut rng, s.band.min_eur_minor, s.band.max_eur_minor);
    Ok(ProductSeed {
        id,
        category_id: cat_id,
        sort_order: n as i32,
        price_eur_minor: price,
        original_price_eur_minor: price::original(&mut rng, price),
        rating_average: None,
        rating_count: 0,
        title_en,
        description_en,
        title_es,
        description_es,
        images: Vec::new(),
    })
}

/// Generates the catalogue from the embedded templates and brand blocklist.
pub fn generate() -> Result<CatalogueSeed, GenerateError> {
    generate_from(TEMPLATES_JSON, BLOCKLIST_TXT)
}

/// Generates a catalogue from template JSON and a blocklist text. Fails with
/// `generate_invalid` on bad templates, an excluded category, a total outside
/// 2,000-5,000 or any text that matches the blocklist.
pub fn generate_from(templates: &str, blocklist: &str) -> Result<CatalogueSeed, GenerateError> {
    let t: Templates = serde_json::from_str(templates)
        .map_err(|_| GenerateError::Invalid("templates json".to_owned()))?;
    let blocklist = Blocklist::parse(blocklist);
    let total = validate(&t, &blocklist)?;
    let mut seed = CatalogueSeed::default();
    seed.products.reserve(total);
    for c in &t.categories {
        let parent = category_id(&c.slug);
        seed.categories.push(CategorySeed {
            id: parent,
            parent_id: None,
            sort_order: c.sort_order,
            name_en: c.name.en.clone(),
            name_es: c.name.es.clone(),
            image: None,
        });
        for s in &c.subcategories {
            let id = category_id(&s.slug);
            seed.categories.push(CategorySeed {
                id,
                parent_id: Some(parent),
                sort_order: s.sort_order,
                name_en: s.name.en.clone(),
                name_es: s.name.es.clone(),
                image: None,
            });
            for n in 1..=s.count {
                seed.products.push(product(s, id, n, &blocklist)?);
            }
        }
    }
    Ok(seed)
}
