//! Story 3-2 QA: cases `search.rs` leaves open. Each test name carries its AC id (T-1);
//! `created_at` is set explicitly (T-5). DB tests need `DATABASE_URL` (C-B1), and every
//! response is validated against the contract by `support::get`.

mod support;

use axum::http::StatusCode;
use serde_json::Value;
use simian_store::PgPool;
use support::get;
use uuid::Uuid;

fn uuid(n: u32) -> Uuid {
    Uuid::from_u128(0x3a00_0000_0000_4000_8000_0000_0000_0000 + u128::from(n))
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

/// One product with an English row; `age` seconds before a fixed instant is its `created_at`.
struct P<'a> {
    id: Uuid,
    cat: Uuid,
    price: i64,
    rating: Option<f64>,
    age: i32,
    title: &'a str,
    desc: &'a str,
}

impl Default for P<'_> {
    fn default() -> Self {
        P {
            id: Uuid::nil(),
            cat: uuid(1),
            price: 100,
            rating: None,
            age: 0,
            title: "Item",
            desc: "plain",
        }
    }
}

async fn insert(pool: &PgPool, p: P<'_>) {
    sqlx::query("INSERT INTO products (id, category_id, sort_order, price_eur_minor, rating_average, rating_count, created_at) VALUES ($1, $2, 0, $3, $4, $5, timestamptz '2026-01-01 00:00:00+00' - make_interval(secs => $6))")
        .bind(p.id)
        .bind(p.cat)
        .bind(p.price)
        .bind(p.rating)
        .bind(i32::from(p.rating.is_some()))
        .bind(p.age)
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO product_translations (product_id, lang, title, description) VALUES ($1, 'en', $2, $3)")
        .bind(p.id)
        .bind(p.title)
        .bind(p.desc)
        .execute(pool)
        .await
        .unwrap();
}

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

/// Follows `next_cursor` from `base` to the end; returns every id in order and the page count.
async fn all_pages(pool: &PgPool, base: &str) -> (Vec<Uuid>, usize) {
    let mut seen = Vec::new();
    let mut pages = 0;
    let mut uri = base.to_owned();
    loop {
        let body = ok(pool, &uri).await;
        pages += 1;
        seen.extend(ids(&body));
        match body["next_cursor"].as_str() {
            Some(c) => uri = format!("{base}&cursor={c}"),
            None => return (seen, pages),
        }
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac1_tsv_columns_are_generated_per_language_with_gin_indexes(pool: PgPool) {
    for table in ["product_translations", "category_translations"] {
        let (generated, expr): (String, String) = sqlx::query_as(
            "SELECT a.attgenerated::text, pg_get_expr(d.adbin, d.adrelid) FROM pg_attribute a JOIN pg_attrdef d ON d.adrelid = a.attrelid AND d.adnum = a.attnum WHERE a.attrelid = $1::regclass AND a.attname = 'tsv'",
        )
        .bind(table)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(generated, "s", "{table}.tsv is a stored generated column");
        assert!(expr.contains("'spanish'"), "{table}: {expr}");
        assert!(expr.contains("'english'"), "{table}: {expr}");
        let gin: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_indexes WHERE tablename = $1 AND indexdef ILIKE '%USING gin (tsv)%'",
        )
        .bind(table)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(gin, 1, "{table} has a GIN index on tsv");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac1_title_word_and_stemmed_forms_find_the_product(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    insert(
        &pool,
        P {
            id: uuid(10),
            title: "Ceramic Teapot",
            desc: "Holds four cups",
            ..P::default()
        },
    )
    .await;
    insert(
        &pool,
        P {
            id: uuid(11),
            age: 1,
            title: "Garden hose",
            desc: "Waters plants",
            ..P::default()
        },
    )
    .await;

    // Title only, case-insensitive.
    assert_eq!(ids(&ok(&pool, "/products?q=TEAPOT").await), [uuid(10)]);
    // English stemming: the plural finds the singular and vice versa.
    assert_eq!(ids(&ok(&pool, "/products?q=teapots").await), [uuid(10)]);
    assert_eq!(ids(&ok(&pool, "/products?q=plant").await), [uuid(11)]);
    // Every word must match (plainto_tsquery is AND).
    assert_eq!(
        ids(&ok(&pool, "/products?q=teapot%20cups").await),
        [uuid(10)]
    );
    assert!(ids(&ok(&pool, "/products?q=teapot%20plants").await).is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac1_q_combined_with_category_searches_only_that_subtree(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    category(&pool, uuid(2), Some(uuid(1))).await;
    category(&pool, uuid(3), None).await;
    for (n, cat, title) in [
        (10, uuid(1), "Steel kettle"),
        (11, uuid(2), "Glass kettle"),
        (12, uuid(3), "Travel kettle"),
        (13, uuid(2), "Steel pan"),
    ] {
        insert(
            &pool,
            P {
                id: uuid(n),
                cat,
                age: n as i32,
                title,
                ..P::default()
            },
        )
        .await;
    }
    let scoped = ok(&pool, &format!("/products?q=kettle&category={}", uuid(1))).await;
    assert_eq!(ids(&scoped), [uuid(10), uuid(11)]);
    let everywhere = ok(&pool, "/products?q=kettle").await;
    assert_eq!(ids(&everywhere), [uuid(10), uuid(11), uuid(12)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac2_gbp_equal_bounds_keep_only_exact_display_price(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    // GBP rate 0.85: 998 -> 848, 999 -> 849, 1000 -> 850, 1001 -> 851, 1002 -> 852.
    for (n, price) in [(10, 998), (11, 999), (12, 1000), (13, 1001), (14, 1002)] {
        insert(
            &pool,
            P {
                id: uuid(n),
                price,
                age: n as i32,
                ..P::default()
            },
        )
        .await;
    }
    let body = ok(
        &pool,
        "/products?min_price_minor=850&max_price_minor=850&currency=GBP",
    )
    .await;
    assert_eq!(ids(&body), [uuid(12)]);
    // EUR bounds are inclusive at both ends.
    let eur = ok(
        &pool,
        "/products?min_price_minor=999&max_price_minor=1001&currency=EUR&sort=price_asc",
    )
    .await;
    assert_eq!(ids(&eur), [uuid(11), uuid(12), uuid(13)]);
    // A currency without bounds filters nothing.
    assert_eq!(ids(&ok(&pool, "/products?currency=USD").await).len(), 5);
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac2_min_rating_is_inclusive_and_excludes_unrated(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    for (n, rating) in [
        (10, Some(3.99)),
        (11, Some(4.0)),
        (12, Some(5.0)),
        (13, None),
        (14, Some(1.0)),
    ] {
        insert(
            &pool,
            P {
                id: uuid(n),
                rating,
                age: n as i32,
                ..P::default()
            },
        )
        .await;
    }
    assert_eq!(
        ids(&ok(&pool, "/products?min_rating=4").await),
        [uuid(11), uuid(12)]
    );
    assert_eq!(ids(&ok(&pool, "/products?min_rating=5").await), [uuid(12)]);
    // min_rating=1 still drops the unrated product.
    let any = ids(&ok(&pool, "/products?min_rating=1").await);
    assert_eq!(any.len(), 4);
    assert!(!any.contains(&uuid(13)));
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac2_ac3_filters_and_sort_together_page_without_gaps(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    category(&pool, uuid(2), Some(uuid(1))).await;
    category(&pool, uuid(3), None).await;
    let mut expected = Vec::new();
    for n in 0..150u32 {
        let cat = [uuid(1), uuid(2), uuid(3)][(n % 3) as usize];
        let price = 1000 + i64::from(n % 4) * 100;
        let rating = Some(f64::from(n % 5 + 1));
        let title = if n % 2 == 0 {
            "Blue lamp"
        } else {
            "Blue chair"
        };
        let id = uuid(100 + (n * 17) % 150);
        insert(
            &pool,
            P {
                id,
                cat,
                price,
                rating,
                age: n as i32,
                title,
                ..P::default()
            },
        )
        .await;
        if cat != uuid(3) && title == "Blue lamp" && rating >= Some(2.0) && price <= 1200 {
            expected.push((-price, id));
        }
    }
    expected.sort();
    let expected: Vec<Uuid> = expected.into_iter().map(|e| e.1).collect();
    assert!(expected.len() > 20, "needs more than one page");
    let base = format!(
        "/products?q=lamp&category={}&min_rating=2&max_price_minor=1200&currency=EUR&sort=price_desc",
        uuid(1)
    );
    let (seen, pages) = all_pages(&pool, &base).await;
    assert_eq!(pages, expected.len().div_ceil(20));
    assert_eq!(seen, expected);
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac3_all_equal_keys_page_by_id_ascending(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    let mut expected = Vec::new();
    for n in 0..41u32 {
        let id = uuid(500 + (n * 13) % 41);
        insert(
            &pool,
            P {
                id,
                rating: Some(4.5),
                ..P::default()
            },
        )
        .await;
        expected.push(id);
    }
    expected.sort();
    for sort in ["price_asc", "price_desc", "rating", "newest"] {
        let (seen, pages) = all_pages(&pool, &format!("/products?sort={sort}")).await;
        assert_eq!(pages, 3, "{sort}");
        assert_eq!(seen, expected, "{sort}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn qa_ac3_default_sort_is_newest_and_its_cursor_is_interchangeable(pool: PgPool) {
    category(&pool, uuid(1), None).await;
    for n in 0..25u32 {
        // Ages run against id order so `newest` differs from the id tie-break.
        insert(
            &pool,
            P {
                id: uuid(10 + n),
                age: 100 - n as i32,
                ..P::default()
            },
        )
        .await;
    }
    let default = ok(&pool, "/products").await;
    let newest = ok(&pool, "/products?sort=newest").await;
    assert_eq!(ids(&default), ids(&newest));
    assert_eq!(ids(&default)[0], uuid(34));
    let cursor = default["next_cursor"].as_str().unwrap();
    assert_eq!(cursor, newest["next_cursor"].as_str().unwrap());
    let rest = ok(&pool, &format!("/products?sort=newest&cursor={cursor}")).await;
    assert_eq!(ids(&rest), (10..15).rev().map(uuid).collect::<Vec<_>>());
    assert!(rest["next_cursor"].is_null());
}
