//! Story 1-5: the fixture catalogue seed. DB tests use `#[sqlx::test]` (C-B1) and need
//! `DATABASE_URL`; the others run without a database.

use std::path::Path;
use std::time::Duration;

use simian_seed::config::{Config, ConfigError};
use simian_seed::fixture;
use simian_store::PgPool;
use uuid::Uuid;

const TIMEOUT: Duration = Duration::from_secs(5);

const TABLES: [&str; 5] = [
    "categories",
    "category_translations",
    "products",
    "product_translations",
    "product_images",
];

async fn count(pool: &PgPool, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Full dump of the five catalogue tables, each ordered by its whole row.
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

async fn row_counts(pool: &PgPool) -> Vec<i64> {
    let mut out = Vec::new();
    for t in TABLES {
        out.push(count(pool, &format!("SELECT count(*) FROM {t}")).await);
    }
    out
}

#[test]
fn ac1_fixture_is_a_repo_file_and_api_does_not_depend_on_seed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let on_disk = std::fs::read_to_string(root.join("data/fixtures/catalogue.json")).unwrap();
    assert_eq!(on_disk, fixture::FIXTURE_JSON);
    let api_manifest = std::fs::read_to_string(root.join("crates/api/Cargo.toml")).unwrap();
    assert!(!api_manifest.contains("simian-seed"));
}

#[test]
fn ac1_fixture_has_eight_top_level_categories_two_levels_and_about_fifty_products() {
    let seed = fixture::load().unwrap();
    let top: Vec<_> = seed
        .categories
        .iter()
        .filter(|c| c.parent_id.is_none())
        .collect();
    assert_eq!(top.len(), 8);
    for t in &top {
        assert!(seed.categories.iter().any(|c| c.parent_id == Some(t.id)));
    }
    let top_ids: Vec<Uuid> = top.iter().map(|c| c.id).collect();
    for c in seed.categories.iter().filter(|c| c.parent_id.is_some()) {
        assert!(
            top_ids.contains(&c.parent_id.unwrap()),
            "deeper than two levels"
        );
    }
    assert!((45..=55).contains(&seed.products.len()));
    for p in &seed.products {
        assert!(!p.images.is_empty());
        for i in &p.images {
            assert!(fixture::is_relative_path(&i.thumbnail_path));
            assert!(fixture::is_relative_path(&i.detail_path));
        }
    }
}

#[test]
fn ac1_fixture_rejects_url_image_paths_and_missing_spanish_text() {
    assert!(!fixture::is_relative_path("https://cdn.example/a.webp"));
    assert!(!fixture::is_relative_path("/abs/a.webp"));
    assert!(!fixture::is_relative_path("a/../b.webp"));
    assert!(!fixture::is_relative_path("data:image/png;base64,AA"));
    assert!(!fixture::is_relative_path("a/b.webp?v=1"));
    assert!(!fixture::is_relative_path("./a.webp"));
    assert!(fixture::is_relative_path(
        "catalogue/products/x/1/thumb.webp"
    ));
    let empty_key =
        fixture::FIXTURE_JSON.replacen("\"slug\": \"electronics\"", "\"slug\": \"\"", 1);
    assert_ne!(empty_key, fixture::FIXTURE_JSON);
    assert_eq!(
        fixture::parse(&empty_key),
        Err(fixture::FixtureError::Invalid(String::new()))
    );
    let missing_es = fixture::FIXTURE_JSON.replacen("\"es\": \"Electrónica\"", "\"es\": \"\"", 1);
    assert_ne!(missing_es, fixture::FIXTURE_JSON);
    assert_eq!(
        fixture::parse(&missing_es),
        Err(fixture::FixtureError::Invalid("electronics".into()))
    );
    let in_parent = fixture::FIXTURE_JSON.replacen(
        "\"category\": \"electronics-phones\"",
        "\"category\": \"electronics\"",
        1,
    );
    assert_ne!(in_parent, fixture::FIXTURE_JSON);
    assert_eq!(
        fixture::parse(&in_parent),
        Err(fixture::FixtureError::Invalid(
            "electronics-phones-1".into()
        ))
    );
}

#[test]
fn ac2_config_fails_naming_the_variable() {
    let missing = Config::from_lookup(|_| None).unwrap_err();
    assert_eq!(missing, ConfigError::Missing("SIMIAN_DATABASE_URL"));
    assert!(missing.to_string().contains("SIMIAN_DATABASE_URL"));
    let bad = Config::from_lookup(|k| match k {
        "SIMIAN_DATABASE_URL" => Some("postgres://u@h/d".into()),
        "SIMIAN_DB_TIMEOUT_MS" => Some("abc".into()),
        _ => None,
    })
    .unwrap_err();
    assert_eq!(bad, ConfigError::Invalid("SIMIAN_DB_TIMEOUT_MS"));
    assert!(bad.to_string().contains("SIMIAN_DB_TIMEOUT_MS"));
    let ok = Config::from_lookup(|k| (k == "SIMIAN_DATABASE_URL").then(|| "x".into())).unwrap();
    assert_eq!(ok.db_timeout, Duration::from_millis(2000));
    assert!(!format!("{ok:?}").contains("\"x\""));
}

#[test]
fn ac2_fixture_holds_no_url_or_credential() {
    let lower = fixture::FIXTURE_JSON.to_lowercase();
    for needle in ["://", "postgres", "password", "secret", "token", "@"] {
        assert!(!lower.contains(needle), "fixture contains {needle}");
    }
}

#[test]
fn ac3_ids_are_uuid_v5_of_the_simian_namespace() {
    // Vectors computed with Python: uuid.uuid5(NAMESPACE, "category:electronics") etc.
    assert_eq!(
        fixture::NAMESPACE,
        Uuid::parse_str("5d3c2f7e-9a41-4b8e-8c16-0f2b7a6e4d93").unwrap()
    );
    let id = fixture::category_id("electronics");
    assert_eq!(id.to_string(), "a0a9c2c0-a319-5c41-969d-2611b81f7f63");
    assert_eq!(id.get_version_num(), 5);
    assert_eq!(
        fixture::product_id("electronics-phones-1").to_string(),
        "a2e9e047-5152-5e15-bf9f-ebf0ffe1cfbe"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_seed_loads_two_level_bilingual_catalogue(pool: PgPool) {
    let counts = simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM categories WHERE parent_id IS NULL"
        )
        .await,
        8
    );
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM categories c JOIN categories p ON p.id = c.parent_id WHERE p.parent_id IS NOT NULL"
        )
        .await,
        0
    );
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM categories p WHERE p.parent_id IS NULL AND NOT EXISTS (SELECT 1 FROM categories c WHERE c.parent_id = p.id)"
        )
        .await,
        0
    );
    let products = count(&pool, "SELECT count(*) FROM products").await;
    assert!((45..=55).contains(&products));
    assert_eq!(products as usize, counts.products);
    for lang in ["en", "es"] {
        assert_eq!(
            count(
                &pool,
                &format!("SELECT count(*) FROM categories c WHERE NOT EXISTS (SELECT 1 FROM category_translations t WHERE t.category_id = c.id AND t.lang = '{lang}' AND t.name <> '')")
            )
            .await,
            0
        );
        assert_eq!(
            count(
                &pool,
                &format!("SELECT count(*) FROM products p WHERE NOT EXISTS (SELECT 1 FROM product_translations t WHERE t.product_id = p.id AND t.lang = '{lang}' AND t.title <> '' AND t.description <> '')")
            )
            .await,
            0
        );
    }
    assert_eq!(
        count(
            &pool,
            "SELECT count(*) FROM (SELECT thumbnail_path AS p FROM product_images UNION ALL SELECT detail_path FROM product_images UNION ALL SELECT image_thumbnail_path FROM categories UNION ALL SELECT image_detail_path FROM categories) x WHERE p LIKE '%://%' OR p LIKE '/%'"
        )
        .await,
        0
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_two_seed_runs_give_an_identical_dump(pool: PgPool) {
    simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    let first = dump(&pool).await;
    simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    assert_eq!(dump(&pool).await, first);
    let id: Uuid = sqlx::query_scalar("SELECT id FROM categories WHERE id = $1")
        .bind(fixture::category_id("electronics"))
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(id, fixture::category_id("electronics"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_rerun_keeps_row_counts(pool: PgPool) {
    let first_counts = simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    let first = row_counts(&pool).await;
    let second_counts = simian_seed::seed_fixture(&pool, TIMEOUT).await.unwrap();
    assert_eq!(row_counts(&pool).await, first);
    assert_eq!(first_counts, second_counts);
    assert_eq!(first[0] as usize, first_counts.categories);
    assert_eq!(first[4] as usize, first_counts.images);
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_2_ac1_flags_set_upserts_one_validated_row(pool: PgPool) {
    use serde_json::json;
    simian_seed::flags::set(&pool, TIMEOUT, "maps.enabled", &json!(false))
        .await
        .unwrap();
    simian_seed::flags::set(&pool, TIMEOUT, "maps.enabled", &json!(true))
        .await
        .unwrap();
    assert_eq!(
        simian_seed::flags::set(&pool, TIMEOUT, "ratelimit.user_burst", &json!(31))
            .await
            .unwrap_err()
            .code(),
        "flag_invalid"
    );
    let rows = simian_store::flags::load_all(&pool, TIMEOUT).await.unwrap();
    assert_eq!(rows, vec![("maps.enabled".to_string(), json!(true))]);
}
