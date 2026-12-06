//! Owner of `categories`, `category_translations`, `products`, `product_translations` and
//! `product_images` (story 1-4, AD-10). Text joins the requested language's row and
//! falls back to the English row per field. Every call has its own timeout (C-8).

use std::time::Duration;

use simian_domain::catalogue::Lang;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{StoreError, bounded};

/// A category or subcategory with its name in the requested language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryRow {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub image_thumbnail_path: Option<String>,
    pub image_detail_path: Option<String>,
}

/// One listing row; the primary image is the one with the lowest `sort_order`.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductSummaryRow {
    pub id: Uuid,
    pub sort_order: i32,
    pub title: String,
    pub price_eur_minor: i64,
    pub original_price_eur_minor: Option<i64>,
    pub rating_average: Option<f64>,
    pub rating_count: i32,
    pub thumbnail_path: Option<String>,
    pub detail_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProductRow {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub price_eur_minor: i64,
    pub original_price_eur_minor: Option<i64>,
    pub rating_average: Option<f64>,
    pub rating_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageRow {
    pub thumbnail_path: String,
    pub detail_path: String,
}

/// Every category, ordered by `sort_order` then id.
pub async fn list_categories(
    pool: &PgPool,
    timeout: Duration,
    lang: Lang,
) -> Result<Vec<CategoryRow>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"SELECT c.id AS "id!", c.parent_id AS "parent_id?", COALESCE(t.name, e.name) AS "name!", c.image_thumbnail_path AS "image_thumbnail_path?", c.image_detail_path AS "image_detail_path?" FROM categories c JOIN category_translations e ON e.category_id = c.id AND e.lang = 'en' LEFT JOIN category_translations t ON t.category_id = c.id AND t.lang = $1 ORDER BY c.sort_order, c.id"#,
            lang.code()
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| CategoryRow {
            id: r.id,
            parent_id: r.parent_id,
            name: r.name,
            image_thumbnail_path: r.image_thumbnail_path,
            image_detail_path: r.image_detail_path,
        })
        .collect())
}

pub async fn category_exists(
    pool: &PgPool,
    timeout: Duration,
    id: Uuid,
) -> Result<bool, StoreError> {
    bounded(
        timeout,
        sqlx::query_scalar!(
            r#"SELECT EXISTS (SELECT 1 FROM categories WHERE id = $1) AS "exists!""#,
            id
        )
        .fetch_one(pool),
    )
    .await
}

/// Up to `limit` products of `category` or of its direct subcategories, ordered by
/// (`sort_order`, id) and strictly after `after` (keyset, never offset).
pub async fn list_products(
    pool: &PgPool,
    timeout: Duration,
    category: Uuid,
    lang: Lang,
    after: Option<(i32, Uuid)>,
    limit: i64,
) -> Result<Vec<ProductSummaryRow>, StoreError> {
    let (after_key, after_id) = after.unzip();
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"SELECT p.id AS "id!", p.sort_order AS "sort_order!", COALESCE(t.title, e.title) AS "title!", p.price_eur_minor AS "price_eur_minor!", p.original_price_eur_minor AS "original_price_eur_minor?", p.rating_average AS "rating_average?", p.rating_count AS "rating_count!", i.thumbnail_path AS "thumbnail_path?", i.detail_path AS "detail_path?" FROM products p JOIN categories c ON c.id = p.category_id JOIN product_translations e ON e.product_id = p.id AND e.lang = 'en' LEFT JOIN product_translations t ON t.product_id = p.id AND t.lang = $2 LEFT JOIN LATERAL (SELECT pi.thumbnail_path, pi.detail_path FROM product_images pi WHERE pi.product_id = p.id ORDER BY pi.sort_order LIMIT 1) i ON true WHERE (p.category_id = $1 OR c.parent_id = $1) AND ($3::int4 IS NULL OR (p.sort_order, p.id) > ($3::int4, $4::uuid)) ORDER BY p.sort_order, p.id LIMIT $5"#,
            category,
            lang.code(),
            after_key,
            after_id,
            limit
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| ProductSummaryRow {
            id: r.id,
            sort_order: r.sort_order,
            title: r.title,
            price_eur_minor: r.price_eur_minor,
            original_price_eur_minor: r.original_price_eur_minor,
            rating_average: r.rating_average,
            rating_count: r.rating_count,
            thumbnail_path: r.thumbnail_path,
            detail_path: r.detail_path,
        })
        .collect())
}

/// One product, or `None` when the id is unknown.
pub async fn get_product(
    pool: &PgPool,
    timeout: Duration,
    id: Uuid,
    lang: Lang,
) -> Result<Option<ProductRow>, StoreError> {
    let row = bounded(
        timeout,
        sqlx::query!(
            r#"SELECT p.id AS "id!", COALESCE(t.title, e.title) AS "title!", COALESCE(t.description, e.description) AS "description!", p.price_eur_minor AS "price_eur_minor!", p.original_price_eur_minor AS "original_price_eur_minor?", p.rating_average AS "rating_average?", p.rating_count AS "rating_count!" FROM products p JOIN product_translations e ON e.product_id = p.id AND e.lang = 'en' LEFT JOIN product_translations t ON t.product_id = p.id AND t.lang = $2 WHERE p.id = $1"#,
            id,
            lang.code()
        )
        .fetch_optional(pool),
    )
    .await?;
    Ok(row.map(|r| ProductRow {
        id: r.id,
        title: r.title,
        description: r.description,
        price_eur_minor: r.price_eur_minor,
        original_price_eur_minor: r.original_price_eur_minor,
        rating_average: r.rating_average,
        rating_count: r.rating_count,
    }))
}

/// A product's images in `sort_order`.
pub async fn product_images(
    pool: &PgPool,
    timeout: Duration,
    product_id: Uuid,
) -> Result<Vec<ImageRow>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"SELECT thumbnail_path AS "thumbnail_path!", detail_path AS "detail_path!" FROM product_images WHERE product_id = $1 ORDER BY sort_order"#,
            product_id
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| ImageRow {
            thumbnail_path: r.thumbnail_path,
            detail_path: r.detail_path,
        })
        .collect())
}
