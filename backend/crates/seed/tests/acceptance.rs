//! Story 1-5: acceptance checks that need no database (QA round 2). They cover the parts of
//! AC-1..AC-4 the fixture and source tree decide; `tests/seed.rs` covers the database rows.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use simian_seed::fixture;

fn backend_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every `.rs` file under `dir`, in a stable order.
fn rust_sources(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                out.push((path, text));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn ac1_api_sources_have_no_seeding_code_path() {
    let sources = rust_sources(&backend_root().join("crates/api/src"));
    assert!(!sources.is_empty());
    for (path, text) in sources {
        for needle in [
            "simian_seed::",
            "seed_fixture",
            "upsert_catalogue",
            "catalogue.json",
        ] {
            assert!(
                !text.contains(needle),
                "{} mentions {needle}",
                path.display()
            );
        }
    }
}

#[test]
fn ac1_seeding_is_not_a_migration() {
    for entry in std::fs::read_dir(backend_root().join("migrations")).unwrap() {
        let path = entry.unwrap().path();
        let sql = std::fs::read_to_string(&path).unwrap().to_lowercase();
        for table in ["categories", "products", "product_images"] {
            assert!(
                !sql.contains(&format!("insert into {table}")),
                "{} inserts into {table}",
                path.display()
            );
        }
    }
}

#[test]
fn ac2_seed_sources_hold_no_database_url_or_credential() {
    let sources = rust_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    assert!(!sources.is_empty());
    for (path, text) in sources {
        let lower = text.to_lowercase();
        for needle in ["postgres://", "postgresql://", "password="] {
            assert!(
                !lower.contains(needle),
                "{} contains {needle}",
                path.display()
            );
        }
    }
}

#[test]
fn ac3_two_fixture_loads_give_identical_seeds() {
    let first = fixture::load().unwrap();
    let second = fixture::load().unwrap();
    assert_eq!(first, second);
    for p in &first.products {
        assert_eq!(p.id.get_version_num(), 5);
    }
    for c in &first.categories {
        assert_eq!(c.id.get_version_num(), 5);
    }
}

#[test]
fn ac4_fixture_ids_are_unique() {
    let seed = fixture::load().unwrap();
    let categories: HashSet<_> = seed.categories.iter().map(|c| c.id).collect();
    assert_eq!(categories.len(), seed.categories.len());
    let products: HashSet<_> = seed.products.iter().map(|p| p.id).collect();
    assert_eq!(products.len(), seed.products.len());
    assert!(categories.is_disjoint(&products));
}

#[test]
fn ac4_fixture_rejects_duplicate_keys() {
    let dup_sub = fixture::FIXTURE_JSON.replacen(
        "\"slug\": \"electronics-audio\"",
        "\"slug\": \"electronics-phones\"",
        1,
    );
    assert_ne!(dup_sub, fixture::FIXTURE_JSON);
    assert_eq!(
        fixture::parse(&dup_sub),
        Err(fixture::FixtureError::Invalid("electronics-phones".into()))
    );

    let dup_top =
        fixture::FIXTURE_JSON.replacen("\"slug\": \"home\"", "\"slug\": \"electronics\"", 1);
    assert_ne!(dup_top, fixture::FIXTURE_JSON);
    assert_eq!(
        fixture::parse(&dup_top),
        Err(fixture::FixtureError::Invalid("electronics".into()))
    );

    let dup_product = fixture::FIXTURE_JSON.replacen(
        "\"slug\": \"electronics-phones-2\"",
        "\"slug\": \"electronics-phones-1\"",
        1,
    );
    assert_ne!(dup_product, fixture::FIXTURE_JSON);
    assert_eq!(
        fixture::parse(&dup_product),
        Err(fixture::FixtureError::Invalid(
            "electronics-phones-1".into()
        ))
    );
}
