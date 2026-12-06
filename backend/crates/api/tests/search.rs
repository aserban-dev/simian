//! Story 3-2: full-text search, filters and stable sorts on `GET /products`.
//! DB tests need `DATABASE_URL` (C-B1); every response is validated against the contract.

mod support;

use std::time::Instant;

use axum::http::StatusCode;
use serde_json::Value;
use simian_store::PgPool;
use support::get;
use uuid::Uuid;

fn uuid(n: u32) -> Uuid {
    Uuid::from_u128(0x2000_0000_0000_4000_8000_0000_0000_0000 + u128::from(n))
}

async fn category(pool: &PgPool, id: Uuid, parent: Option<Uuid>) {
    sqlx::query("INSERT INTO categories (id, parent_id, sort_order) VALUES ($1, $2, 0)")
        .bind(id)
        .bind(parent)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO category_translations (category_id, lang, name) VALUES ($1, 'en', 'Cat')",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

/// Inserts a product; `age` orders `created_at` explicitly (T-5), larger is older.
#[allow(clippy::too_many_arguments)]
async fn product(
    pool: &PgPool,
    id: Uuid,
    cat: Uuid,
    price: i64,
    rating: Option<f64>,
    age: i32,
    title_en: &str,
    desc_en: &str,
    title_es: Option<&str>,
) {
    sqlx::query("INSERT INTO products (id, category_id, sort_order, price_eur_minor, rating_average, rating_count, created_at) VALUES ($1, $2, 0, $3, $4, $5, timestamptz '2026-01-01 00:00:00+00' - make_interval(secs => $6))")
        .bind(id)
        .bind(cat)
        .bind(price)
        .bind(rating)
        .bind(i32::from(rating.is_some()))
        .bind(age)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO product_translations (product_id, lang, title, description) VALUES ($1, 'en', $2, $3)")
        .bind(id)
        .bind(title_en)
        .bind(desc_en)
        .execute(pool)
        .await
        .unwrap();
    if let Some(t) = title_es {
        sqlx::query("INSERT INTO product_translations (product_id, lang, title, description) VALUES ($1, 'es', $2, 'descripcion')")
            .bind(id)
            .bind(t)
            .execute(pool)
            .await
            .unwrap();
    }
}

type Row = (Uuid, i64, Option<f64>, i32);

fn ids(body: &Value) -> Vec<Uuid> {
    body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| Uuid::parse_str(i["id"].as_str().unwrap()).unwrap())
        .collect()
}

async fn ok(pool: &PgPool, uri: &str) -> Value {
    get(pool, "/products", uri, StatusCode::OK).await
}

async fn bad(pool: &PgPool, uri: &str, field: &str) {
    let body = get(pool, "/products", uri, StatusCode::BAD_REQUEST).await;
    assert_eq!(body["code"], "validation_failed", "{uri}");
    assert!(body["fields"].get(field).is_some(), "{uri}: {body}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_q_matches_description_and_both_languages(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    product(
        &pool,
        uuid(10),
        uuid(1),
        100,
        None,
        0,
        "Plain",
        "A sturdy kettle",
        None,
    )
    .await;
    product(
        &pool,
        uuid(11),
        uuid(1),
        100,
        None,
        1,
        "Other",
        "Nothing",
        Some("Sartén grande"),
    )
    .await;
    product(
        &pool,
        uuid(12),
        uuid(1),
        100,
        None,
        2,
        "Unrelated",
        "Nothing",
        None,
    )
    .await;

    assert_eq!(ids(&ok(&pool, "/products?q=kettle").await), [uuid(10)]);
    assert_eq!(
        ids(&ok(&pool, "/products?q=sart%C3%A9n&lang=es").await),
        [uuid(11)]
    );
    // The English row still counts when lang=es.
    assert_eq!(
        ids(&ok(&pool, "/products?q=kettle&lang=es").await),
        [uuid(10)]
    );
    let none = ok(&pool, "/products?q=zzzz").await;
    assert_eq!(none["items"].as_array().unwrap().len(), 0);
    assert!(none["next_cursor"].is_null());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac2_category_descendants_rating_and_unknown_category(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    category(&pool, uuid(2), Some(uuid(1))).await;
    category(&pool, uuid(3), Some(uuid(2))).await;
    category(&pool, uuid(4), None).await;
    product(&pool, uuid(10), uuid(1), 100, Some(4.5), 0, "A", "x", None).await;
    product(&pool, uuid(11), uuid(2), 100, Some(3.0), 1, "B", "x", None).await;
    product(&pool, uuid(12), uuid(3), 100, None, 2, "C", "x", None).await;
    product(&pool, uuid(13), uuid(4), 100, Some(5.0), 3, "D", "x", None).await;

    let top = ok(&pool, &format!("/products?category={}", uuid(1))).await;
    assert_eq!(ids(&top), [uuid(10), uuid(11), uuid(12)]);
    let rated = ok(&pool, "/products?min_rating=4&sort=rating").await;
    assert_eq!(ids(&rated), [uuid(13), uuid(10)]);
    let body = get(
        &pool,
        "/products",
        &format!("/products?category={}", uuid(99)),
        StatusCode::NOT_FOUND,
    )
    .await;
    assert_eq!(body["code"], "not_found");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac2_usd_bounds_use_the_display_price(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    // USD rate 1.1: 913 -> 1004, 914 -> 1005, 1000 -> 1100, 1001 -> 1101.
    for (n, price) in [(10, 913), (11, 914), (12, 1000), (13, 1001), (14, 5000)] {
        product(
            &pool,
            uuid(n),
            uuid(1),
            price,
            None,
            n as i32,
            "P",
            "x",
            None,
        )
        .await;
    }
    let body = ok(
        &pool,
        "/products?min_price_minor=1005&max_price_minor=1100&currency=USD&sort=price_asc",
    )
    .await;
    assert_eq!(ids(&body), [uuid(11), uuid(12)]);
    // 913 is in the widened SQL range (min 913) but its display price (1004) is below 1005.
    let only_max = ok(
        &pool,
        "/products?max_price_minor=1000&currency=EUR&sort=price_desc",
    )
    .await;
    assert_eq!(ids(&only_max), [uuid(12), uuid(11), uuid(10)]);
    // An upper bound whose EUR conversion overflows means "no upper bound".
    let huge = ok(
        &pool,
        "/products?max_price_minor=9223372036854775807&currency=GBP&sort=price_asc",
    )
    .await;
    assert_eq!(ids(&huge).len(), 5);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac2_display_filter_refetches_to_fill_pages(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    // 10 products at 913 EUR (USD 1004, inside the widened SQL range but dropped by the
    // display filter) sort first, so the first store fetch keeps only 11 of 21 rows.
    let mut expected = Vec::new();
    for n in 0..40u32 {
        let price = if n < 10 { 913 } else { 914 + i64::from(n) };
        product(
            &pool,
            uuid(200 + n),
            uuid(1),
            price,
            None,
            0,
            "P",
            "x",
            None,
        )
        .await;
        if n >= 10 {
            expected.push(uuid(200 + n));
        }
    }
    let base = "/products?min_price_minor=1005&currency=USD&sort=price_asc";
    let first = ok(&pool, base).await;
    assert_eq!(ids(&first).len(), 20);
    let cursor = first["next_cursor"].as_str().unwrap().to_owned();
    let second = ok(&pool, &format!("{base}&cursor={cursor}")).await;
    assert!(second["next_cursor"].is_null());
    let mut seen = ids(&first);
    seen.extend(ids(&second));
    assert_eq!(seen, expected);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac2_invalid_parameters_are_validation_failed(pool: PgPool) {
    for (uri, field) in [
        ("/products?min_price_minor=100", "currency"),
        ("/products?max_price_minor=100", "currency"),
        (
            "/products?min_price_minor=500&max_price_minor=100&currency=EUR",
            "max_price_minor",
        ),
        (
            "/products?min_price_minor=-1&currency=EUR",
            "min_price_minor",
        ),
        (
            "/products?max_price_minor=1.5&currency=EUR",
            "max_price_minor",
        ),
        ("/products?min_rating=0", "min_rating"),
        ("/products?min_rating=6", "min_rating"),
        ("/products?min_rating=x", "min_rating"),
        ("/products?sort=relevance", "sort"),
        ("/products?currency=JPY", "currency"),
        ("/products?q=%20%20", "q"),
        ("/products?category=nope", "category"),
        ("/products?q=a%00b", "q"),
        (
            "/products?min_price_minor=9223372036854775807&currency=GBP",
            "min_price_minor",
        ),
    ] {
        bad(&pool, uri, field).await;
    }
    let long = "a".repeat(201);
    bad(&pool, &format!("/products?q={long}"), "q").await;
    let ok200 = "a".repeat(200);
    ok(&pool, &format!("/products?q={ok200}")).await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_every_sort_pages_in_full_order_with_id_tiebreak(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    let mut all = Vec::new();
    for n in 0..45u32 {
        let id = uuid(100 + (n * 7) % 45);
        let price = i64::from(n % 5) * 100 + 100;
        let rating = (n % 3 != 0).then(|| f64::from(n % 5 + 1));
        let age = (n % 4) as i32;
        product(&pool, id, uuid(1), price, rating, age, "P", "x", None).await;
        all.push((id, price, rating, age));
    }
    let mut expected: Vec<(&str, Vec<Uuid>)> = Vec::new();
    let mut by = |name: &'static str, key: &dyn Fn(&Row) -> i64| {
        let mut v = all.clone();
        v.sort_by_key(|r| (key(r), r.0));
        expected.push((name, v.into_iter().map(|r| r.0).collect()));
    };
    by("price_asc", &|r| r.1);
    by("price_desc", &|r| -r.1);
    by("rating", &|r| -r.2.map_or(0, |x| (x * 1_000_000.0) as i64));
    by("newest", &|r| i64::from(r.3));
    for (sort, order) in expected {
        let mut seen = Vec::new();
        let mut uri = format!("/products?sort={sort}");
        let mut pages = 0;
        loop {
            let body = ok(&pool, &uri).await;
            pages += 1;
            seen.extend(ids(&body));
            match body["next_cursor"].as_str() {
                Some(c) => uri = format!("/products?sort={sort}&cursor={c}"),
                None => break,
            }
        }
        assert_eq!(pages, 3, "{sort}");
        assert_eq!(seen, order, "{sort}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_cursor_is_bound_to_its_query_and_garbage_is_rejected(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    for n in 0..25u32 {
        product(
            &pool,
            uuid(10 + n),
            uuid(1),
            100 + i64::from(n),
            None,
            n as i32,
            "P",
            "x",
            None,
        )
        .await;
    }
    let page = ok(&pool, "/products?sort=price_asc").await;
    let cursor = page["next_cursor"].as_str().unwrap().to_owned();
    assert_eq!(cursor.len(), 48);
    ok(&pool, &format!("/products?sort=price_asc&cursor={cursor}")).await;
    for other in [
        "sort=rating",
        "sort=price_asc&q=P",
        "sort=price_asc&lang=es",
        "sort=price_asc&min_rating=1",
        "sort=price_asc&max_price_minor=9&currency=USD",
        "sort=price_asc&max_price_minor=9&currency=EUR",
        "sort=price_asc&min_price_minor=0&currency=EUR",
        "sort=price_asc&category=20000000-0000-4000-8000-000000000001",
    ] {
        bad(
            &pool,
            &format!("/products?{other}&cursor={cursor}"),
            "cursor",
        )
        .await;
    }
    bad(&pool, "/products?cursor=abc", "cursor").await;
    let legacy = &cursor[..32];
    bad(
        &pool,
        &format!("/products?sort=price_asc&cursor={legacy}"),
        "cursor",
    )
    .await;
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_search_p95_is_within_500_ms_on_5000_products(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    sqlx::query("INSERT INTO products (id, category_id, sort_order, price_eur_minor, created_at) SELECT ('30000000-0000-4000-8000-' || lpad(g::text, 12, '0'))::uuid, $1, 0, 100 + g, timestamptz '2026-01-01 00:00:00+00' - make_interval(secs => g) FROM generate_series(1, 5000) g")
        .bind(uuid(1))
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO product_translations (product_id, lang, title, description) SELECT id, 'en', 'Item ' || sort_order || ' widget' || (price_eur_minor % 50), 'Durable ' || (price_eur_minor % 7) || ' kettle' FROM products")
        .execute(&pool)
        .await
        .unwrap();
    let mut times = Vec::new();
    for i in 0..50u32 {
        let uri = format!("/products?q=widget{}&sort=price_desc", i % 50);
        let start = Instant::now();
        ok(&pool, &uri).await;
        times.push(start.elapsed());
    }
    times.sort();
    let p95 = times[(times.len() * 95).div_ceil(100) - 1];
    assert!(p95.as_millis() <= 500, "p95 {p95:?}");
}
