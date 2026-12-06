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

/// One distinct (source, licence) pair of the attributed images (story 10-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditSourceRow {
    pub source: String,
    pub license: String,
}

/// One attributed `product_images` row; `creator_name` is `None` when unknown (C-7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreditRow {
    pub product_id: Uuid,
    pub sort_order: i32,
    pub source: String,
    pub license: String,
    pub creator_name: Option<String>,
    pub source_url: String,
}

/// Every distinct (source, licence) pair of attributed images, ordered by source then
/// licence. Rows without attribution are left out.
pub async fn list_credit_sources(
    pool: &PgPool,
    timeout: Duration,
) -> Result<Vec<CreditSourceRow>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"SELECT DISTINCT source AS "source!", license AS "license!" FROM product_images WHERE source IS NOT NULL ORDER BY 1, 2"#
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| CreditSourceRow {
            source: r.source,
            license: r.license,
        })
        .collect())
}

/// Up to `limit` attributed images ordered by (`product_id`, `sort_order`) and strictly
/// after `after` (keyset, never offset). One row per product image, so an image reused
/// by several products appears once per product.
pub async fn list_credits(
    pool: &PgPool,
    timeout: Duration,
    after: Option<(Uuid, i32)>,
    limit: i64,
) -> Result<Vec<CreditRow>, StoreError> {
    let (after_id, after_sort) = after.unzip();
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"SELECT product_id AS "product_id!", sort_order AS "sort_order!", source AS "source!", license AS "license!", creator_name AS "creator_name?", source_url AS "source_url!" FROM product_images WHERE source IS NOT NULL AND ($1::uuid IS NULL OR (product_id, sort_order) > ($1::uuid, $2::int4)) ORDER BY product_id, sort_order LIMIT $3"#,
            after_id,
            after_sort,
            limit
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| CreditRow {
            product_id: r.product_id,
            sort_order: r.sort_order,
            source: r.source,
            license: r.license,
            creator_name: r.creator_name,
            source_url: r.source_url,
        })
        .collect())
}

/// One category to seed; `parent_id` is `None` for a top-level category.
/// Ids are derived by the caller (`simian-seed`), so a re-run updates the same rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorySeed {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub sort_order: i32,
    pub name_en: String,
    pub name_es: String,
    /// CDN paths (thumbnail, detail), never URLs.
    pub image: Option<ImageRow>,
}

/// One product to seed with its English and Spanish text and its images in order.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductSeed {
    pub id: Uuid,
    pub category_id: Uuid,
    pub sort_order: i32,
    pub price_eur_minor: i64,
    pub original_price_eur_minor: Option<i64>,
    pub rating_average: Option<f64>,
    pub rating_count: i32,
    pub title_en: String,
    pub description_en: String,
    pub title_es: String,
    pub description_es: String,
    pub images: Vec<ImageRow>,
}

/// A whole catalogue to seed. Categories must list parents before their children.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CatalogueSeed {
    pub categories: Vec<CategorySeed>,
    pub products: Vec<ProductSeed>,
}

/// Inserts or updates every row of `seed` in one transaction; any failure rolls it all back.
/// Images are keyed by `(product_id, sort_order)` with `sort_order` 0.., and a product's
/// images beyond its list are deleted, so re-running leaves identical rows. Each statement,
/// `BEGIN` and `COMMIT` is bounded by `timeout` (C-8). Only `simian-seed` calls this.
pub async fn upsert_catalogue(
    pool: &PgPool,
    timeout: Duration,
    seed: &CatalogueSeed,
) -> Result<(), StoreError> {
    let mut tx = bounded(timeout, pool.begin()).await?;
    for c in &seed.categories {
        let (thumb, detail) = match &c.image {
            Some(i) => (
                Some(i.thumbnail_path.as_str()),
                Some(i.detail_path.as_str()),
            ),
            None => (None, None),
        };
        bounded(
            timeout,
            sqlx::query!(
                r#"INSERT INTO categories (id, parent_id, sort_order, image_thumbnail_path, image_detail_path) VALUES ($1, $2, $3, $4, $5) ON CONFLICT (id) DO UPDATE SET parent_id = EXCLUDED.parent_id, sort_order = EXCLUDED.sort_order, image_thumbnail_path = EXCLUDED.image_thumbnail_path, image_detail_path = EXCLUDED.image_detail_path"#,
                c.id,
                c.parent_id,
                c.sort_order,
                thumb,
                detail
            )
            .execute(&mut *tx),
        )
        .await?;
        for (lang, name) in [(Lang::En, &c.name_en), (Lang::Es, &c.name_es)] {
            bounded(
                timeout,
                sqlx::query!(
                    r#"INSERT INTO category_translations (category_id, lang, name) VALUES ($1, $2, $3) ON CONFLICT (category_id, lang) DO UPDATE SET name = EXCLUDED.name"#,
                    c.id,
                    lang.code(),
                    name
                )
                .execute(&mut *tx),
            )
            .await?;
        }
    }
    for p in &seed.products {
        bounded(
            timeout,
            sqlx::query!(
                r#"INSERT INTO products (id, category_id, sort_order, price_eur_minor, original_price_eur_minor, rating_average, rating_count) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (id) DO UPDATE SET category_id = EXCLUDED.category_id, sort_order = EXCLUDED.sort_order, price_eur_minor = EXCLUDED.price_eur_minor, original_price_eur_minor = EXCLUDED.original_price_eur_minor, rating_average = EXCLUDED.rating_average, rating_count = EXCLUDED.rating_count"#,
                p.id,
                p.category_id,
                p.sort_order,
                p.price_eur_minor,
                p.original_price_eur_minor,
                p.rating_average,
                p.rating_count
            )
            .execute(&mut *tx),
        )
        .await?;
        for (lang, title, description) in [
            (Lang::En, &p.title_en, &p.description_en),
            (Lang::Es, &p.title_es, &p.description_es),
        ] {
            bounded(
                timeout,
                sqlx::query!(
                    r#"INSERT INTO product_translations (product_id, lang, title, description) VALUES ($1, $2, $3, $4) ON CONFLICT (product_id, lang) DO UPDATE SET title = EXCLUDED.title, description = EXCLUDED.description"#,
                    p.id,
                    lang.code(),
                    title,
                    description
                )
                .execute(&mut *tx),
            )
            .await?;
        }
        for (i, image) in p.images.iter().enumerate() {
            let sort_order = i32::try_from(i).map_err(|_| StoreError::Unavailable)?;
            bounded(
                timeout,
                sqlx::query!(
                    r#"INSERT INTO product_images (product_id, sort_order, thumbnail_path, detail_path) VALUES ($1, $2, $3, $4) ON CONFLICT (product_id, sort_order) DO UPDATE SET thumbnail_path = EXCLUDED.thumbnail_path, detail_path = EXCLUDED.detail_path"#,
                    p.id,
                    sort_order,
                    image.thumbnail_path,
                    image.detail_path
                )
                .execute(&mut *tx),
            )
            .await?;
        }
        let kept = i32::try_from(p.images.len()).map_err(|_| StoreError::Unavailable)?;
        bounded(
            timeout,
            sqlx::query!(
                r#"DELETE FROM product_images WHERE product_id = $1 AND sort_order >= $2"#,
                p.id,
                kept
            )
            .execute(&mut *tx),
        )
        .await?;
    }
    bounded(timeout, tx.commit()).await
}
