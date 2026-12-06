//! Public catalogue read endpoints (story 1-4): `GET /categories`, `GET /products`
//! and `GET /products/{id}`, as defined in `openapi/simian.yaml`.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use simian_domain::catalogue::{Cursor, Lang, PAGE_SIZE, discount_percentage, rating_average};
use simian_domain::currency::{Currency, convert_unit as currency_convert, filter_bounds_to_eur};
use simian_store::StoreError;
use simian_store::catalogue::{
    self as store, CategoryRow, ProductQuery, ProductSort, ProductSummaryRow,
};
use tracing::warn;
use uuid::Uuid;

use crate::{AppState, currencies, problem, validation_failed};

type Params = Result<Query<HashMap<String, String>>, axum::extract::rejection::QueryRejection>;

/// `lang` from the query; English when absent (FR-29.AC-4).
fn lang(params: &HashMap<String, String>) -> Result<Lang, Response> {
    match params.get("lang") {
        None => Ok(Lang::default()),
        Some(v) => Lang::parse(v).ok_or_else(|| validation_failed("lang", "invalid")),
    }
}

fn unavailable(e: StoreError) -> Response {
    warn!(event = "catalogue_read_failed", error_code = e.code());
    problem(
        StatusCode::SERVICE_UNAVAILABLE,
        "unavailable",
        "Service Unavailable",
    )
}

fn not_found() -> Response {
    problem(StatusCode::NOT_FOUND, "not_found", "Not Found")
}

/// A `CdnImage`, or `null` when the row has no image (C-7). `alt_text` is the
/// localised name or title.
fn image(thumbnail: Option<String>, detail: Option<String>, alt_text: &str) -> Value {
    match (thumbnail, detail) {
        (Some(t), Some(d)) => json!({"thumbnail_path": t, "detail_path": d, "alt_text": alt_text}),
        _ => Value::Null,
    }
}

fn category_json(row: CategoryRow) -> Value {
    json!({
        "id": row.id.to_string(),
        "name": row.name,
        "image": image(row.image_thumbnail_path, row.image_detail_path, &row.name),
    })
}

/// The top-level categories in `sort_order`, each with its children (FR-11).
pub async fn list_categories(State(state): State<AppState>, params: Params) -> Response {
    let Ok(Query(params)) = params else {
        return validation_failed("query", "invalid");
    };
    let lang = match lang(&params) {
        Ok(l) => l,
        Err(r) => return r,
    };
    let rows = match store::list_categories(&state.pool, state.db_timeout, lang).await {
        Ok(rows) => rows,
        Err(e) => return unavailable(e),
    };
    let mut children: HashMap<Uuid, Vec<Value>> = HashMap::new();
    let mut top = Vec::new();
    for row in rows {
        match row.parent_id {
            Some(parent) => children.entry(parent).or_default().push(category_json(row)),
            None => top.push(row),
        }
    }
    let items: Vec<Value> = top
        .into_iter()
        .map(|row| {
            let kids = children.remove(&row.id).unwrap_or_default();
            let mut value = category_json(row);
            value["children"] = Value::Array(kids);
            value
        })
        .collect();
    Json(json!({ "items": items })).into_response()
}

/// FNV-1a 64 over the canonical text of a query (cursor binding, not security).
fn fnv1a(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Encodes a keyset position bound to the query fingerprint (48 chars).
fn encode_cursor(sort_key: i64, id: Uuid, fingerprint: u64) -> String {
    let c = Cursor {
        sort_key,
        id: id.into_bytes(),
    };
    format!("{}{:016x}", c.encode(), fingerprint)
}

fn decode_cursor(text: &str, fingerprint: u64) -> Option<(i64, Uuid)> {
    if text.len() != 48 || !text.is_ascii() {
        return None;
    }
    let (head, tail) = text.split_at(32);
    if tail != format!("{fingerprint:016x}") {
        return None;
    }
    let c = Cursor::decode(head)?;
    Some((c.sort_key, Uuid::from_bytes(c.id)))
}

fn int_param(
    params: &HashMap<String, String>,
    field: &str,
    min: i64,
    max: i64,
) -> Result<Option<i64>, Response> {
    match params.get(field) {
        None => Ok(None),
        Some(v) => match v.parse::<i64>() {
            Ok(n) if (min..=max).contains(&n) => Ok(Some(n)),
            _ => Err(validation_failed(field, "invalid")),
        },
    }
}

/// One keyset page of products: full-text `q`, `category` with descendants, price and
/// rating filters and a stable sort (FR-12, FR-14, FR-15, FR-16).
pub async fn list_products(State(state): State<AppState>, params: Params) -> Response {
    let Ok(Query(params)) = params else {
        return validation_failed("query", "invalid");
    };
    let lang = match lang(&params) {
        Ok(l) => l,
        Err(r) => return r,
    };
    let category = match params.get("category").map(|v| Uuid::parse_str(v)) {
        None => None,
        Some(Err(_)) => return validation_failed("category", "invalid"),
        Some(Ok(id)) => Some(id),
    };
    let q = match params.get("q") {
        None => None,
        // PostgreSQL text cannot hold NUL, so reject it here rather than fail the query.
        Some(v) if v.trim().is_empty() || v.contains('\0') || v.chars().count() > 200 => {
            return validation_failed("q", "invalid");
        }
        Some(v) => Some(v.clone()),
    };
    let sort = match params.get("sort") {
        None => ProductSort::Newest,
        Some(v) => match ProductSort::parse(v) {
            Some(s) => s,
            None => return validation_failed("sort", "invalid"),
        },
    };
    let currency = match params.get("currency") {
        None => None,
        Some(v) => match Currency::parse(v) {
            Some(c) => Some(c),
            None => return validation_failed("currency", "invalid"),
        },
    };
    let min_price = match int_param(&params, "min_price_minor", 0, i64::MAX) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let max_price = match int_param(&params, "max_price_minor", 0, i64::MAX) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let min_rating = match int_param(&params, "min_rating", 1, 5) {
        Ok(v) => v.map(|n| n as i32),
        Err(r) => return r,
    };
    if (min_price.is_some() || max_price.is_some()) && currency.is_none() {
        return validation_failed("currency", "required");
    }
    if let (Some(min), Some(max)) = (min_price, max_price)
        && max < min
    {
        return validation_failed("max_price_minor", "invalid");
    }
    let rate_ppm = currency.map(|c| currencies::rate_source().rate(c).rate_ppm);
    let mut min_eur = None;
    let mut max_eur = None;
    if let Some(rate) = rate_ppm {
        if let Some(min) = min_price {
            match filter_bounds_to_eur(min, 0, rate) {
                Some((lo, _)) => min_eur = Some(lo),
                None => return validation_failed("min_price_minor", "invalid"),
            }
        }
        if let Some(max) = max_price {
            // An overflowing upper bound means "no upper bound".
            max_eur = filter_bounds_to_eur(0, max, rate).map(|(_, hi)| hi);
        }
    }
    let fingerprint = {
        let get = |k: &str| params.get(k).map_or("", String::as_str);
        let canonical = [
            get("q"),
            get("category"),
            get("min_price_minor"),
            get("max_price_minor"),
            get("currency"),
            get("min_rating"),
            sort.code(),
            lang.code(),
        ]
        .join("\u{1f}");
        fnv1a(&canonical)
    };
    let mut after = match params.get("cursor") {
        None => None,
        Some(text) => match decode_cursor(text, fingerprint) {
            Some(after) => Some(after),
            None => return validation_failed("cursor", "invalid"),
        },
    };
    if let Some(category) = category {
        match store::category_exists(&state.pool, state.db_timeout, category).await {
            Ok(true) => {}
            Ok(false) => return not_found(),
            Err(e) => return unavailable(e),
        }
    }
    let query = ProductQuery {
        lang,
        category,
        q,
        min_price_eur_minor: min_eur,
        max_price_eur_minor: max_eur,
        min_rating,
        sort,
    };
    let display_filter = min_price.is_some() || max_price.is_some();
    let page = PAGE_SIZE as usize;
    let mut kept: Vec<ProductSummaryRow> = Vec::new();
    loop {
        let rows = match store::search_products(
            &state.pool,
            state.db_timeout,
            &query,
            after,
            PAGE_SIZE + 1,
        )
        .await
        {
            Ok(rows) => rows,
            Err(e) => return unavailable(e),
        };
        let short = rows.len() < page + 1;
        after = rows.last().map(|r| (r.sort_key, r.id));
        for row in rows {
            let in_range = !display_filter
                || rate_ppm
                    .and_then(|rate| currency_convert(row.price_eur_minor, rate))
                    .is_some_and(|p| {
                        min_price.is_none_or(|m| p >= m) && max_price.is_none_or(|m| p <= m)
                    });
            if in_range {
                kept.push(row);
            }
        }
        if kept.len() > page || short {
            break;
        }
    }
    let has_more = kept.len() > page;
    kept.truncate(page);
    let next_cursor = match kept.last() {
        Some(last) if has_more => Value::String(encode_cursor(last.sort_key, last.id, fingerprint)),
        _ => Value::Null,
    };
    let items: Vec<Value> = kept
        .into_iter()
        .map(|r| {
            json!({
                "id": r.id.to_string(),
                "price_eur_minor": r.price_eur_minor,
                "original_price_eur_minor": discount_percentage(r.price_eur_minor, r.original_price_eur_minor)
                    .and(r.original_price_eur_minor),
                "discount_percentage": discount_percentage(r.price_eur_minor, r.original_price_eur_minor),
                "rating_average": rating_average(r.rating_average, r.rating_count),
                "rating_count": r.rating_count,
                "primary_image": image(r.thumbnail_path, r.detail_path, &r.title),
                "name": r.title,
            })
        })
        .collect();
    Json(json!({ "items": items, "next_cursor": next_cursor })).into_response()
}

/// One product with its images in `sort_order` (FR-13.AC-1, FR-18).
pub async fn get_product(
    State(state): State<AppState>,
    id: Result<Path<String>, axum::extract::rejection::PathRejection>,
    params: Params,
) -> Response {
    let Some(id) = id.ok().and_then(|Path(id)| Uuid::parse_str(&id).ok()) else {
        return validation_failed("id", "invalid");
    };
    let Ok(Query(params)) = params else {
        return validation_failed("query", "invalid");
    };
    let lang = match lang(&params) {
        Ok(l) => l,
        Err(r) => return r,
    };
    let product = match store::get_product(&state.pool, state.db_timeout, id, lang).await {
        Ok(Some(p)) => p,
        Ok(None) => return not_found(),
        Err(e) => return unavailable(e),
    };
    let images = match store::product_images(&state.pool, state.db_timeout, id).await {
        Ok(rows) => rows,
        Err(e) => return unavailable(e),
    };
    let discount = discount_percentage(product.price_eur_minor, product.original_price_eur_minor);
    let images: Vec<Value> = images
        .into_iter()
        .map(|i| image(Some(i.thumbnail_path), Some(i.detail_path), &product.title))
        .collect();
    Json(json!({
        "id": product.id.to_string(),
        "name": product.title,
        "description": product.description,
        "price_eur_minor": product.price_eur_minor,
        "original_price_eur_minor": discount.and(product.original_price_eur_minor),
        "discount_percentage": discount,
        "rating_average": rating_average(product.rating_average, product.rating_count),
        "rating_count": product.rating_count,
        "images": images,
    }))
    .into_response()
}
