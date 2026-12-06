//! Story 10-2: public `GET /credits` from attributed `product_images` rows. DB tests
//! need `DATABASE_URL` (C-B1); every response is validated against the contract (C-B3).

mod support;

use std::collections::HashSet;

use axum::http::StatusCode;
use serde_json::{Value, json};
use simian_store::PgPool;
use support::get;

fn uuid(n: u32) -> uuid::Uuid {
    uuid::Uuid::from_u128(0x2000_0000_0000_4000_8000_0000_0000_0000 + u128::from(n))
}

async fn product(pool: &PgPool, id: uuid::Uuid) {
    let category = uuid(9999);
    sqlx::query("INSERT INTO categories (id, sort_order) VALUES ($1, 0) ON CONFLICT DO NOTHING")
        .bind(category)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO products (id, category_id, sort_order, price_eur_minor) VALUES ($1, $2, 0, 1999)")
        .bind(id)
        .bind(category)
        .execute(pool)
        .await
        .unwrap();
}

/// Inserts one image row; `attr` is (source, license, creator, url) or `None` for a
/// fixture-style row with no attribution.
async fn image(
    pool: &PgPool,
    product_id: uuid::Uuid,
    sort: i32,
    attr: Option<(&str, &str, Option<&str>, &str)>,
) -> Result<(), sqlx::Error> {
    let (source, license, creator, url) = match attr {
        Some((s, l, c, u)) => (Some(s), Some(l), c, Some(u)),
        None => (None, None, None, None),
    };
    sqlx::query("INSERT INTO product_images (product_id, sort_order, thumbnail_path, detail_path, source, license, creator_name, source_url) VALUES ($1, $2, 't.webp', 'd.webp', $3, $4, $5, $6)")
        .bind(product_id)
        .bind(sort)
        .bind(source)
        .bind(license)
        .bind(creator)
        .bind(url)
        .execute(pool)
        .await
        .map(|_| ())
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_10_2_ac1_no_attributed_images_is_an_empty_page(pool: PgPool) {
    let p = uuid(1);
    product(&pool, p).await;
    image(&pool, p, 0, None).await.unwrap();
    image(&pool, p, 1, None).await.unwrap();
    let body = get(&pool, "/credits", "/credits", StatusCode::OK).await;
    assert_eq!(
        body,
        json!({"sources": [], "items": [], "next_cursor": null})
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_10_2_ac1_pages_by_cursor_with_sources_on_every_page(pool: PgPool) {
    // 25 attributed rows over 5 products (two pairs), plus unattributed rows.
    let mut expected = Vec::new();
    for n in 0..5 {
        let p = uuid(n);
        product(&pool, p).await;
        for s in 0..5 {
            let (source, license) = if (n + s as u32).is_multiple_of(2) {
                ("Openverse", "CC BY 4.0")
            } else {
                ("Burst", "Burst licence")
            };
            let url = format!("https://example.org/{n}/{s}");
            let creator = format!("Creator {n}-{s}");
            image(&pool, p, s, Some((source, license, Some(&creator), &url)))
                .await
                .unwrap();
            expected.push(url);
        }
        image(&pool, p, 9, None).await.unwrap();
    }
    let sources = json!([
        {"source": "Burst", "license": "Burst licence"},
        {"source": "Openverse", "license": "CC BY 4.0"},
    ]);

    let first = get(&pool, "/credits", "/credits", StatusCode::OK).await;
    assert_eq!(first["sources"], sources);
    assert_eq!(first["items"].as_array().unwrap().len(), 20);
    let cursor = first["next_cursor"].as_str().expect("cursor on first page");

    let second = get(
        &pool,
        "/credits",
        &format!("/credits?cursor={cursor}"),
        StatusCode::OK,
    )
    .await;
    assert_eq!(second["sources"], sources);
    assert_eq!(second["items"].as_array().unwrap().len(), 5);
    assert!(second["next_cursor"].is_null());

    let seen: Vec<String> = first["items"]
        .as_array()
        .unwrap()
        .iter()
        .chain(second["items"].as_array().unwrap())
        .map(|i| i["source_url"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(seen.iter().collect::<HashSet<_>>().len(), 25, "duplicates");
    assert_eq!(seen, expected, "keyset order (product_id, sort_order)");
    let item = &first["items"][0];
    assert_eq!(item["source"], "Openverse");
    assert_eq!(item["license"], "CC BY 4.0");
    assert_eq!(item["creator_name"], "Creator 0-0");
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_10_2_ac1_unknown_creator_is_null(pool: PgPool) {
    let p = uuid(1);
    product(&pool, p).await;
    image(
        &pool,
        p,
        0,
        Some(("Openverse", "CC0", None, "https://example.org/a")),
    )
    .await
    .unwrap();
    let body = get(&pool, "/credits", "/credits", StatusCode::OK).await;
    assert_eq!(body["items"][0]["creator_name"], Value::Null);
    assert_eq!(body["items"][0]["source_url"], "https://example.org/a");
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_10_2_ac1_bad_cursor_is_validation_failed(pool: PgPool) {
    let body = get(
        &pool,
        "/credits",
        "/credits?cursor=abc",
        StatusCode::BAD_REQUEST,
    )
    .await;
    assert_eq!(body["code"], "validation_failed");
    assert!(body["fields"]["cursor"].is_string());
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_10_2_ac1_database_rejects_bad_attribution(pool: PgPool) {
    let p = uuid(1);
    product(&pool, p).await;
    let bad = [
        Some(("Openverse", "CC0", None, "http://example.org/a")),
        Some(("  ", "CC0", None, "https://example.org/a")),
        Some(("Openverse", "", None, "https://example.org/a")),
        Some(("Openverse", "CC0", Some(" "), "https://example.org/a")),
    ];
    for (i, attr) in bad.into_iter().enumerate() {
        assert!(
            image(&pool, p, i as i32, attr).await.is_err(),
            "row {i} accepted"
        );
    }
    let partial = sqlx::query("INSERT INTO product_images (product_id, sort_order, thumbnail_path, detail_path, source) VALUES ($1, 50, 't', 'd', 'Openverse')")
        .bind(p)
        .execute(&pool)
        .await;
    assert!(partial.is_err(), "source without licence and url accepted");
}
