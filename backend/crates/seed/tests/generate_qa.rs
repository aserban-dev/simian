//! Story 11-1 QA: acceptance tests added after implementation (T-1). The `sqlx::test`
//! tests need `DATABASE_URL` (C-B1); the others need no database.

use std::path::Path;
use std::time::Duration;

use simian_seed::generate::{BLOCKLIST_TXT, Blocklist, TEMPLATES_JSON, generate};
use simian_store::PgPool;
use simian_store::catalogue::CatalogueSeed;

/// FNV-1a 64 of the catalogue's `Debug` rendering: a stable fingerprint without new crates.
fn fingerprint(c: &CatalogueSeed) -> u64 {
    format!("{c:?}")
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

/// Pinned output of the committed templates (SM-3). A deliberate template, blocklist or
/// generator change updates this value in the same commit; any other change is a bug.
const GOLDEN_FINGERPRINT: u64 = 14_194_512_209_330_319_054;
const GOLDEN_PRODUCTS: usize = 2_304;

#[test]
fn ac3_output_matches_the_pinned_fingerprint_across_builds() {
    let c = generate().unwrap();
    assert_eq!(c.products.len(), GOLDEN_PRODUCTS);
    assert_eq!(
        fingerprint(&c),
        GOLDEN_FINGERPRINT,
        "generated catalogue changed; if intended, update GOLDEN_FINGERPRINT"
    );
}

#[test]
fn ac1_top_level_categories_are_exactly_the_spec_eight() {
    let c = generate().unwrap();
    let names: Vec<&str> = c
        .categories
        .iter()
        .filter(|x| x.parent_id.is_none())
        .map(|x| x.name_en.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "Clothing",
            "Shoes",
            "Phones & accessories",
            "Computers",
            "Sport",
            "Bags & accessories",
            "Beauty",
            "Home",
        ]
    );
    let subs = c.categories.len() - names.len();
    assert!(subs >= 8, "each top-level category has subcategories");
}

#[test]
fn ac2_every_product_has_distinct_spanish_text_and_every_category_a_spanish_name() {
    let c = generate().unwrap();
    for p in &c.products {
        assert_ne!(p.title_en, p.title_es, "{}", p.title_en);
        assert_ne!(p.description_en, p.description_es, "{}", p.description_en);
    }
    for x in &c.categories {
        assert!(!x.name_es.trim().is_empty());
    }
}

#[test]
fn ac2_no_category_name_matches_the_blocklist() {
    let b = Blocklist::parse(BLOCKLIST_TXT);
    for x in &generate().unwrap().categories {
        assert!(!b.matches(&x.name_en), "{}", x.name_en);
        assert!(!b.matches(&x.name_es), "{}", x.name_es);
    }
}

#[test]
fn ac2_blocklist_is_non_trivial_and_case_insensitive() {
    let entries = BLOCKLIST_TXT
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .count();
    assert!(entries >= 50, "blocklist has {entries} entries");
    let b = Blocklist::parse(BLOCKLIST_TXT);
    for brand in ["Nike", "ADIDAS", "apple", "Samsung"] {
        assert!(b.matches(&format!("a {brand} item")), "{brand}");
    }
}

#[test]
fn ac4_templates_and_blocklist_are_the_committed_repo_files() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    let templates = std::fs::read_to_string(data.join("templates/catalogue.json")).unwrap();
    assert_eq!(templates, TEMPLATES_JSON);
    let blocklist = std::fs::read_to_string(data.join("brand-blocklist/brands.txt")).unwrap();
    assert_eq!(blocklist, BLOCKLIST_TXT);
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generate");
    for f in ["mod.rs", "rng.rs", "price.rs"] {
        let code = std::fs::read_to_string(src.join(f)).unwrap().to_lowercase();
        for bad in ["dummyjson", "fakestore", "http://", "https://", "reqwest"] {
            assert!(!code.contains(bad), "{f} mentions {bad}");
        }
    }
}

const TIMEOUT: Duration = Duration::from_secs(60);
const TABLES: [&str; 5] = [
    "categories",
    "category_translations",
    "products",
    "product_translations",
    "product_images",
];

async fn dump(pool: &PgPool) -> Vec<String> {
    let mut out = Vec::new();
    for t in TABLES {
        let sql = format!(
            "SELECT coalesce(string_agg(row_to_json(t)::text, E'\\n' ORDER BY row_to_json(t)::text), '') FROM {t} t"
        );
        out.push(
            sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(sql))
                .fetch_one(pool)
                .await
                .unwrap(),
        );
    }
    out
}

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_seed_generated_writes_every_product_in_both_languages(pool: PgPool) {
    let counts = simian_seed::seed_generated(&pool, TIMEOUT).await.unwrap();
    let c = generate().unwrap();
    assert_eq!(counts.products, c.products.len());
    assert_eq!(counts.categories, c.categories.len());
    assert_eq!(counts.images, 0);
    assert_eq!(
        count(&pool, "SELECT count(*) FROM products").await,
        c.products.len() as i64
    );
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM categories WHERE parent_id IS NULL"
        )
        .await,
        8
    );
    for lang in ["en", "es"] {
        let sql = format!("SELECT count(*) FROM product_translations WHERE lang = '{lang}'");
        assert_eq!(count(&pool, &sql).await, c.products.len() as i64, "{lang}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_two_generated_seed_runs_give_an_identical_dump(pool: PgPool) {
    simian_seed::seed_generated(&pool, TIMEOUT).await.unwrap();
    let first = dump(&pool).await;
    simian_seed::seed_generated(&pool, TIMEOUT).await.unwrap();
    assert_eq!(dump(&pool).await, first);
}
