//! `data/category-queries.yaml`: the search queries of each generated subcategory. Queries
//! come only from this file, never from product titles (story 11-3, AC-1).

use std::collections::BTreeMap;

use serde::Deserialize;
use simian_store::catalogue::CatalogueSeed;
use uuid::Uuid;

use super::ImagesError;
use crate::fixture::category_id;

pub const QUERIES_YAML: &str = include_str!("../../../../data/category-queries.yaml");

#[derive(Deserialize)]
struct File {
    subcategories: BTreeMap<String, Vec<String>>,
}

/// Subcategory slug -> queries, in file order within an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryMap {
    pub entries: BTreeMap<String, Vec<String>>,
}

impl QueryMap {
    /// Parses `yaml` and checks it against `seed`: every subcategory of the seed has an entry
    /// of 1-3 non-blank queries, no entry names an unknown subcategory, and no query contains
    /// a product title.
    pub fn parse(yaml: &str, seed: &CatalogueSeed) -> Result<QueryMap, ImagesError> {
        let file: File = serde_yaml_ng::from_str(yaml).map_err(|_| ImagesError::MapInvalid)?;
        let ids: BTreeMap<Uuid, &String> = file
            .subcategories
            .keys()
            .map(|slug| (category_id(slug), slug))
            .collect();
        let subs: Vec<Uuid> = seed
            .categories
            .iter()
            .filter(|c| c.parent_id.is_some())
            .map(|c| c.id)
            .collect();
        if subs.iter().any(|id| !ids.contains_key(id)) || ids.keys().any(|id| !subs.contains(id)) {
            return Err(ImagesError::MapInvalid);
        }
        let titles: Vec<String> = seed
            .products
            .iter()
            .flat_map(|p| [p.title_en.to_lowercase(), p.title_es.to_lowercase()])
            .collect();
        for queries in file.subcategories.values() {
            if queries.is_empty() || queries.len() > 3 {
                return Err(ImagesError::MapInvalid);
            }
            for q in queries {
                let lower = q.trim().to_lowercase();
                if lower.is_empty() || titles.iter().any(|t| lower.contains(t.as_str())) {
                    return Err(ImagesError::MapInvalid);
                }
            }
        }
        Ok(QueryMap {
            entries: file.subcategories,
        })
    }
}
