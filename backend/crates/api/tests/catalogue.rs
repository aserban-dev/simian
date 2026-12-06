//! Story 1-4: catalogue tables and the public read endpoints. DB tests need
//! `DATABASE_URL` (C-B1). Every response body is validated against the schema the
//! contract declares for its status (AC-6, AD-3).

use std::collections::HashSet;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use simian_api::{AppState, app};
use simian_store::PgPool;
use tower::ServiceExt;

fn contract() -> Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../openapi/simian.yaml"
    ))
    .expect("contract file");
    serde_yaml_ng::from_str(&text).expect("valid yaml")
}

fn resolve<'a>(doc: &'a Value, node: &'a Value) -> &'a Value {
    let mut node = node;
    while let Some(r) = node.get("$ref").and_then(Value::as_str) {
        node = doc
            .pointer(r.strip_prefix('#').expect("local ref"))
            .expect("ref target");
    }
    node
}

/// Minimal OpenAPI 3.0 schema check: `$ref`, `allOf`, `nullable`, `type`, `format`
/// (uuid, int32, int64), `enum`, `required`, `properties` (no unknown members),
/// `items` and `additionalProperties`.
fn check(doc: &Value, schema: &Value, value: &Value, at: &str, errors: &mut Vec<String>) {
    let schema = resolve(doc, schema);
    if value.is_null() {
        if schema["nullable"] != true {
            errors.push(format!("{at}: null but not nullable"));
        }
        return;
    }
    if let Some(all) = schema["allOf"].as_array() {
        for s in all {
            check(doc, s, value, at, errors);
        }
    }
    if let Some(allowed) = schema["enum"].as_array()
        && !allowed.contains(value)
    {
        errors.push(format!("{at}: {value} not in enum"));
    }
    match schema["type"].as_str() {
        Some("object") => {
            let Some(obj) = value.as_object() else {
                return errors.push(format!("{at}: not an object"));
            };
            for r in schema["required"].as_array().into_iter().flatten() {
                if !obj.contains_key(r.as_str().unwrap()) {
                    errors.push(format!("{at}: missing {r}"));
                }
            }
            for (k, v) in obj {
                if let Some(p) = schema["properties"].get(k) {
                    check(doc, p, v, &format!("{at}.{k}"), errors);
                } else if let Some(extra) = schema.get("additionalProperties") {
                    check(doc, extra, v, &format!("{at}.{k}"), errors);
                } else {
                    errors.push(format!("{at}: unknown member {k}"));
                }
            }
        }
        Some("array") => match value.as_array() {
            Some(items) => {
                for (i, v) in items.iter().enumerate() {
                    check(doc, &schema["items"], v, &format!("{at}[{i}]"), errors);
                }
            }
            None => errors.push(format!("{at}: not an array")),
        },
        Some("string") => match value.as_str() {
            Some(s) if schema["format"] == "uuid" && uuid::Uuid::parse_str(s).is_err() => {
                errors.push(format!("{at}: not a uuid"))
            }
            Some(_) => {}
            None => errors.push(format!("{at}: not a string")),
        },
        Some("integer") => {
            let ok = match schema["format"].as_str() {
                Some("int32") => value.as_i64().is_some_and(|n| i32::try_from(n).is_ok()),
                _ => value.as_i64().is_some(),
            };
            if !ok {
                errors.push(format!("{at}: not an integer of its format"));
            }
        }
        Some("number") if !value.is_number() => errors.push(format!("{at}: not a number")),
        _ => {}
    }
}

/// Sends `GET uri`, checks the status and validates the body against the schema the
/// contract declares for `operation` and that status; returns the body.
async fn get(pool: &PgPool, operation: &str, uri: &str, status: StatusCode) -> Value {
    let state = AppState {
        pool: pool.clone(),
        db_timeout: Duration::from_secs(5),
        flags: Default::default(),
    };
    let response = app(state)
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), status, "{uri}");
    let content_type = response.headers()["content-type"]
        .to_str()
        .unwrap()
        .to_owned();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).expect("json body");

    let doc = contract();
    let op = &doc["paths"][operation]["get"];
    let declared = resolve(&doc, &op["responses"][status.as_str()]);
    let (media, entry) = declared["content"]
        .as_object()
        .and_then(|c| c.iter().next())
        .unwrap_or_else(|| panic!("{operation} declares no body for {status}"));
    assert_eq!(&content_type, media, "{uri}");
    let mut errors = Vec::new();
    check(&doc, &entry["schema"], &body, "$", &mut errors);
    assert!(errors.is_empty(), "{uri}: {errors:?}");
    body
}

fn uuid(n: u32) -> uuid::Uuid {
    uuid::Uuid::from_u128(0x1000_0000_0000_4000_8000_0000_0000_0000 + u128::from(n))
}

async fn category(
    pool: &PgPool,
    id: uuid::Uuid,
    parent: Option<uuid::Uuid>,
    sort: i32,
    en: &str,
    es: Option<&str>,
) {
    sqlx::query("INSERT INTO categories (id, parent_id, sort_order, image_thumbnail_path, image_detail_path) VALUES ($1, $2, $3, $4, $5)")
        .bind(id)
        .bind(parent)
        .bind(sort)
        .bind(format!("categories/{id}/300.webp"))
        .bind(format!("categories/{id}/1200.webp"))
        .execute(pool)
        .await
        .unwrap();
    for (lang, name) in [("en", Some(en)), ("es", es)] {
        if let Some(name) = name {
            sqlx::query(
                "INSERT INTO category_translations (category_id, lang, name) VALUES ($1, $2, $3)",
            )
            .bind(id)
            .bind(lang)
            .bind(name)
            .execute(pool)
            .await
            .unwrap();
        }
    }
}

async fn product(pool: &PgPool, id: uuid::Uuid, category: uuid::Uuid, sort: i32) {
    sqlx::query("INSERT INTO products (id, category_id, sort_order, price_eur_minor) VALUES ($1, $2, $3, 1999)")
        .bind(id)
        .bind(category)
        .bind(sort)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO product_translations (product_id, lang, title, description) VALUES ($1, 'en', $2, 'English description')")
        .bind(id)
        .bind(format!("Product {id}"))
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_migrations_create_the_catalogue_tables(pool: PgPool) {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables WHERE table_schema = 'public'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for t in [
        "categories",
        "products",
        "product_translations",
        "category_translations",
        "product_images",
    ] {
        assert!(tables.iter().any(|x| x == t), "missing table {t}");
    }
    // C-7 at the schema: an average without ratings is rejected.
    let c = uuid(1);
    category(&pool, c, None, 0, "Home", None).await;
    let bad = sqlx::query("INSERT INTO products (id, category_id, sort_order, price_eur_minor, rating_average, rating_count) VALUES ($1, $2, 0, 100, 4.0, 0)")
        .bind(uuid(2))
        .bind(c)
        .execute(&pool)
        .await;
    assert!(bad.is_err());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac2_categories_are_top_level_in_sort_order_with_children(pool: PgPool) {
    // Inserted out of order: sort_order 7..0.
    for i in 0..8u32 {
        category(
            &pool,
            uuid(i),
            None,
            7 - i as i32,
            &format!("Top {i}"),
            None,
        )
        .await;
    }
    category(&pool, uuid(100), Some(uuid(7)), 2, "Child B", None).await;
    category(&pool, uuid(101), Some(uuid(7)), 1, "Child A", None).await;

    let body = get(&pool, "/categories", "/categories", StatusCode::OK).await;
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 8);
    let names: Vec<&str> = items.iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "Top 7", "Top 6", "Top 5", "Top 4", "Top 3", "Top 2", "Top 1", "Top 0"
        ]
    );
    let children: Vec<&str> = items[0]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(children, ["Child A", "Child B"]);
    assert!(items[1]["children"].as_array().unwrap().is_empty());
    assert_eq!(
        items[0]["image"]["thumbnail_path"],
        format!("categories/{}/300.webp", uuid(7))
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_products_page_by_cursor_without_duplicates_or_gaps(pool: PgPool) {
    let top = uuid(1);
    category(&pool, top, None, 0, "Top", None).await;
    category(&pool, uuid(2), Some(top), 0, "Sub A", None).await;
    category(&pool, uuid(3), Some(top), 1, "Sub B", None).await;
    // 45 products across both subcategories; sort keys repeat so id breaks ties.
    let mut expected = Vec::new();
    for n in 0..45u32 {
        let id = uuid(1000 + n);
        let sub = if n % 2 == 0 { uuid(2) } else { uuid(3) };
        product(&pool, id, sub, (n % 4) as i32).await;
        expected.push(((n % 4) as i32, id));
    }
    expected.sort();

    let mut seen = Vec::new();
    let mut uri = format!("/products?category={top}");
    let mut pages = 0;
    loop {
        let body = get(&pool, "/products", &uri, StatusCode::OK).await;
        pages += 1;
        for item in body["items"].as_array().unwrap() {
            seen.push(uuid::Uuid::parse_str(item["id"].as_str().unwrap()).unwrap());
        }
        match body["next_cursor"].as_str() {
            Some(cursor) => uri = format!("/products?category={top}&cursor={cursor}"),
            None => break,
        }
    }
    assert_eq!(pages, 3);
    assert_eq!(seen.len(), 45);
    assert_eq!(seen.iter().collect::<HashSet<_>>().len(), 45, "duplicates");
    let order: Vec<_> = expected.into_iter().map(|(_, id)| id).collect();
    assert_eq!(seen, order);

    // A subcategory lists only its own products.
    let body = get(
        &pool,
        "/products",
        &format!("/products?category={}", uuid(3)),
        StatusCode::OK,
    )
    .await;
    assert_eq!(body["items"].as_array().unwrap().len(), 20);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_bad_parameters_are_validation_failed_and_unknown_category_is_404(pool: PgPool) {
    category(&pool, uuid(1), None, 0, "Top", None).await;
    for uri in [
        "/products".to_owned(),
        "/products?category=nope".to_owned(),
        format!("/products?category={}&cursor=not-a-cursor", uuid(1)),
        format!("/products?category={}&lang=fr", uuid(1)),
        // Decodes, but its sort key is outside the int4 column's range.
        format!(
            "/products?category={}&cursor={}",
            uuid(1),
            simian_domain::catalogue::Cursor {
                sort_key: i64::MAX,
                id: [0; 16]
            }
            .encode()
        ),
        "/categories?lang=fr".to_owned(),
    ] {
        let op = if uri.starts_with("/categories") {
            "/categories"
        } else {
            "/products"
        };
        let body = get(&pool, op, &uri, StatusCode::BAD_REQUEST).await;
        assert_eq!(body["code"], "validation_failed", "{uri}");
    }
    let body = get(
        &pool,
        "/products",
        &format!("/products?category={}", uuid(9)),
        StatusCode::NOT_FOUND,
    )
    .await;
    assert_eq!(body["code"], "not_found");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_text_is_localised_per_field_with_english_fallback(pool: PgPool) {
    let c = uuid(1);
    category(&pool, c, None, 0, "Kitchen", Some("Cocina")).await;
    category(&pool, uuid(2), None, 1, "Garden", None).await;
    let p = uuid(10);
    product(&pool, p, c, 0).await;
    // Spanish title only: the description falls back to English.
    sqlx::query(
        "INSERT INTO product_translations (product_id, lang, title) VALUES ($1, 'es', 'Sartén')",
    )
    .bind(p)
    .execute(&pool)
    .await
    .unwrap();

    let body = get(&pool, "/categories", "/categories?lang=es", StatusCode::OK).await;
    assert_eq!(body["items"][0]["name"], "Cocina");
    assert_eq!(body["items"][1]["name"], "Garden");
    let en = get(&pool, "/categories", "/categories", StatusCode::OK).await;
    assert_eq!(en["items"][0]["name"], "Kitchen");

    let body = get(
        &pool,
        "/products/{id}",
        &format!("/products/{p}?lang=es"),
        StatusCode::OK,
    )
    .await;
    assert_eq!(body["name"], "Sartén");
    assert_eq!(body["description"], "English description");

    let list = get(
        &pool,
        "/products",
        &format!("/products?category={c}&lang=es"),
        StatusCode::OK,
    )
    .await;
    let item = &list["items"][0];
    assert_eq!(item["name"], "Sartén");
    // C-7: no ratings and no discount are null, never 0.
    assert_eq!(item["rating_count"], 0);
    assert!(item["rating_average"].is_null());
    assert!(item["original_price_eur_minor"].is_null());
    assert!(item["discount_percentage"].is_null());
    assert!(item["primary_image"].is_null());
    assert!(body["rating_average"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac5_product_detail_has_images_in_sort_order_as_paths(pool: PgPool) {
    let c = uuid(1);
    category(&pool, c, None, 0, "Top", None).await;
    let p = uuid(10);
    product(&pool, p, c, 0).await;
    sqlx::query("UPDATE products SET original_price_eur_minor = 2665, rating_average = 4.5, rating_count = 2 WHERE id = $1")
        .bind(p)
        .execute(&pool)
        .await
        .unwrap();
    for sort in [2, 0, 1] {
        sqlx::query("INSERT INTO product_images (product_id, sort_order, thumbnail_path, detail_path) VALUES ($1, $2, $3, $4)")
            .bind(p)
            .bind(sort)
            .bind(format!("products/{p}/{sort}-300.webp"))
            .bind(format!("products/{p}/{sort}-1200.webp"))
            .execute(&pool)
            .await
            .unwrap();
    }

    let body = get(
        &pool,
        "/products/{id}",
        &format!("/products/{p}"),
        StatusCode::OK,
    )
    .await;
    let images = body["images"].as_array().unwrap();
    let details: Vec<&str> = images
        .iter()
        .map(|i| i["detail_path"].as_str().unwrap())
        .collect();
    assert_eq!(
        details,
        [0, 1, 2]
            .map(|s| format!("products/{p}/{s}-1200.webp"))
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    for i in images {
        assert!(!i["thumbnail_path"].as_str().unwrap().contains("://"));
        assert_eq!(i["alt_text"], format!("Product {p}"));
    }
    assert_eq!(body["original_price_eur_minor"], 2665);
    assert_eq!(body["discount_percentage"], 25);
    assert_eq!(body["rating_average"], 4.5);

    let list = get(
        &pool,
        "/products",
        &format!("/products?category={c}"),
        StatusCode::OK,
    )
    .await;
    assert_eq!(
        list["items"][0]["primary_image"]["thumbnail_path"],
        format!("products/{p}/0-300.webp")
    );

    let missing = get(
        &pool,
        "/products/{id}",
        &format!("/products/{}", uuid(99)),
        StatusCode::NOT_FOUND,
    )
    .await;
    assert_eq!(missing["code"], "not_found");
    let bad = get(
        &pool,
        "/products/{id}",
        "/products/not-a-uuid",
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert_eq!(bad["code"], "validation_failed");
}

/// Every `.rs` file under `dir`, recursively.
fn rust_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

const CATALOGUE_TABLES: [&str; 5] = [
    "categories",
    "category_translations",
    "products",
    "product_translations",
    "product_images",
];

/// True when `text` has SQL that reads or writes one of the catalogue tables
/// (`FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE` followed by the table name).
fn names_catalogue_table(text: &str) -> bool {
    let words: Vec<String> = text
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    words.windows(2).any(|w| {
        ["from", "join", "into", "update", "table"].contains(&w[0].as_str())
            && CATALOGUE_TABLES.contains(&w[1].as_str())
    })
}

#[test]
fn ac1_only_store_catalogue_queries_the_catalogue_tables() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let owner = crates.join("store/src/catalogue").canonicalize().unwrap();
    let mut files = Vec::new();
    for krate in ["domain", "store", "integrations", "api", "seed"] {
        rust_files(&crates.join(krate).join("src"), &mut files);
    }
    let mut owner_hits = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        if !names_catalogue_table(&text) {
            continue;
        }
        let file = file.canonicalize().unwrap();
        assert!(
            file.starts_with(&owner),
            "{} queries a catalogue table outside store::catalogue (AD-10)",
            file.display()
        );
        owner_hits += 1;
    }
    assert!(
        owner_hits > 0,
        "store::catalogue queries no catalogue table"
    );
}

#[test]
fn ac1_the_table_matcher_sees_sql_and_ignores_prose() {
    assert!(names_catalogue_table("SELECT 1 FROM products p"));
    assert!(names_catalogue_table("left join product_images i ON"));
    assert!(names_catalogue_table("INSERT INTO category_translations ("));
    assert!(!names_catalogue_table(
        "//! `GET /categories` lists the products"
    ));
}

#[test]
fn ac3_contract_and_store_have_no_offset_pagination() {
    let doc = contract();
    let params: Vec<String> = doc["paths"]["/products"]["get"]["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| resolve(&doc, p)["name"].as_str().unwrap().to_owned())
        .collect();
    // Story 3-1 adds search and filter parameters; paging stays cursor-only.
    assert!(params.iter().any(|p| p == "cursor"));
    for banned in ["offset", "page", "page_size", "limit", "skip"] {
        assert!(!params.iter().any(|p| p == banned), "{banned}");
    }
    let store = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../store/src/catalogue/mod.rs"
    ))
    .unwrap();
    // Code only: doc comments may say "never offset".
    let code: String = store
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(!code.to_ascii_uppercase().contains("OFFSET"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_offset_and_page_parameters_do_not_move_the_listing(pool: PgPool) {
    let c = uuid(1);
    category(&pool, c, None, 0, "Top", None).await;
    for n in 0..25u32 {
        product(&pool, uuid(1000 + n), c, n as i32).await;
    }
    let first = get(
        &pool,
        "/products",
        &format!("/products?category={c}"),
        StatusCode::OK,
    )
    .await;
    for extra in ["offset=20", "page=2", "skip=20"] {
        let body = get(
            &pool,
            "/products",
            &format!("/products?category={c}&{extra}"),
            StatusCode::OK,
        )
        .await;
        assert_eq!(body["items"], first["items"], "{extra}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_rows_added_before_the_cursor_cause_no_duplicates_or_gaps(pool: PgPool) {
    let c = uuid(1);
    category(&pool, c, None, 0, "Top", None).await;
    for n in 0..30u32 {
        product(&pool, uuid(1000 + n), c, 10 + n as i32).await;
    }
    let page1 = get(
        &pool,
        "/products",
        &format!("/products?category={c}"),
        StatusCode::OK,
    )
    .await;
    let ids = |body: &Value| -> Vec<String> {
        body["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap().to_owned())
            .collect()
    };
    let first = ids(&page1);
    assert_eq!(first.len(), 20);
    // A product sorted before everything already served: offset paging would
    // repeat the last row of page 1; keyset paging must not.
    product(&pool, uuid(5000), c, 0).await;
    let cursor = page1["next_cursor"].as_str().unwrap();
    let page2 = get(
        &pool,
        "/products",
        &format!("/products?category={c}&cursor={cursor}"),
        StatusCode::OK,
    )
    .await;
    let second = ids(&page2);
    assert!(page2["next_cursor"].is_null());
    let expected: Vec<String> = (20..30u32).map(|n| uuid(1000 + n).to_string()).collect();
    assert_eq!(second, expected);
    assert!(second.iter().all(|id| !first.contains(id)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_empty_category_has_no_items_and_no_cursor(pool: PgPool) {
    let c = uuid(1);
    category(&pool, c, None, 0, "Top", None).await;
    let body = get(
        &pool,
        "/products",
        &format!("/products?category={c}"),
        StatusCode::OK,
    )
    .await;
    assert!(body["items"].as_array().unwrap().is_empty());
    assert!(body["next_cursor"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_children_and_listing_fall_back_to_english_per_row(pool: PgPool) {
    let top = uuid(1);
    category(&pool, top, None, 0, "Kitchen", Some("Cocina")).await;
    category(&pool, uuid(2), Some(top), 0, "Pans", Some("Sartenes")).await;
    category(&pool, uuid(3), Some(top), 1, "Knives", None).await;
    let translated = uuid(10);
    let english_only = uuid(11);
    product(&pool, translated, uuid(2), 0).await;
    product(&pool, english_only, uuid(3), 1).await;
    sqlx::query("INSERT INTO product_translations (product_id, lang, title, description) VALUES ($1, 'es', 'Sartén', 'Descripción')")
        .bind(translated)
        .execute(&pool)
        .await
        .unwrap();

    let cats = get(&pool, "/categories", "/categories?lang=es", StatusCode::OK).await;
    let children: Vec<&str> = cats["items"][0]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(children, ["Sartenes", "Knives"]);
    assert_eq!(cats["items"][0]["image"]["alt_text"], "Cocina");

    let list = get(
        &pool,
        "/products",
        &format!("/products?category={top}&lang=es"),
        StatusCode::OK,
    )
    .await;
    let names: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        ["Sartén".to_owned(), format!("Product {english_only}")]
    );

    let detail = get(
        &pool,
        "/products/{id}",
        &format!("/products/{translated}?lang=es"),
        StatusCode::OK,
    )
    .await;
    assert_eq!(detail["description"], "Descripción");
    let detail = get(
        &pool,
        "/products/{id}",
        &format!("/products/{translated}?lang=en"),
        StatusCode::OK,
    )
    .await;
    assert_eq!(detail["name"], format!("Product {translated}"));
    assert_eq!(detail["description"], "English description");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_ratings_with_count_show_the_average_and_no_discount_is_null(pool: PgPool) {
    let c = uuid(1);
    category(&pool, c, None, 0, "Top", None).await;
    let p = uuid(10);
    product(&pool, p, c, 0).await;
    // The CHECK requires original > price; 2000 over 1999 is a 0.05% discount,
    // which rounds to 0%, so it is reported as no discount: both fields are null.
    sqlx::query("UPDATE products SET original_price_eur_minor = 2000, rating_average = 3.5, rating_count = 4 WHERE id = $1")
        .bind(p)
        .execute(&pool)
        .await
        .unwrap();
    let list = get(
        &pool,
        "/products",
        &format!("/products?category={c}"),
        StatusCode::OK,
    )
    .await;
    let item = &list["items"][0];
    assert_eq!(item["rating_average"], 3.5);
    assert_eq!(item["rating_count"], 4);
    assert!(item["original_price_eur_minor"].is_null());
    assert!(item["discount_percentage"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac5_product_without_images_has_an_empty_list_and_alt_text_is_localised(pool: PgPool) {
    let c = uuid(1);
    category(&pool, c, None, 0, "Top", None).await;
    let bare = uuid(10);
    product(&pool, bare, c, 0).await;
    let body = get(
        &pool,
        "/products/{id}",
        &format!("/products/{bare}"),
        StatusCode::OK,
    )
    .await;
    assert_eq!(body["images"], serde_json::json!([]));

    let p = uuid(11);
    product(&pool, p, c, 1).await;
    sqlx::query(
        "INSERT INTO product_translations (product_id, lang, title) VALUES ($1, 'es', 'Sartén')",
    )
    .bind(p)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("INSERT INTO product_images (product_id, sort_order, thumbnail_path, detail_path) VALUES ($1, 0, 'products/x/0-300.webp', 'products/x/0-1200.webp')")
        .bind(p)
        .execute(&pool)
        .await
        .unwrap();
    let body = get(
        &pool,
        "/products/{id}",
        &format!("/products/{p}?lang=es"),
        StatusCode::OK,
    )
    .await;
    let image = &body["images"][0];
    assert_eq!(image["alt_text"], "Sartén");
    assert_eq!(image["thumbnail_path"], "products/x/0-300.webp");
    assert!(!image["detail_path"].as_str().unwrap().starts_with('/'));
}

#[test]
fn ac6_validator_rejects_a_response_that_breaks_the_contract() {
    let doc = contract();
    let schema = serde_json::json!({"$ref": "#/components/schemas/ProductSummary"});
    let bad = serde_json::json!({
        "id": "x", "name": "n", "price_eur_minor": 1.5, "original_price_eur_minor": null,
        "discount_percentage": null, "rating_average": 0, "rating_count": null, "extra": 1
    });
    let mut errors = Vec::new();
    check(&doc, &schema, &bad, "$", &mut errors);
    for needle in [
        "$.id: not a uuid",
        "$.price_eur_minor",
        "$.rating_count: null",
        "missing \"primary_image\"",
        "unknown member extra",
    ] {
        assert!(
            errors.iter().any(|e| e.contains(needle)),
            "{needle} not in {errors:?}"
        );
    }
}
