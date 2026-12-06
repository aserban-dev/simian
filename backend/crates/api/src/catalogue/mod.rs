//! Public catalogue read endpoints (story 1-4): `GET /categories`, `GET /products`
//! and `GET /products/{id}`, as defined in `openapi/simian.yaml`.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use simian_domain::catalogue::{Cursor, Lang, PAGE_SIZE, discount_percentage, rating_average};
use simian_store::StoreError;
use simian_store::catalogue::{self as store, CategoryRow};
use tracing::warn;
use uuid::Uuid;

use crate::{AppState, problem, validation_failed};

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

/// One keyset page of a category's products (FR-12.AC-1).
pub async fn list_products(State(state): State<AppState>, params: Params) -> Response {
    let Ok(Query(params)) = params else {
        return validation_failed("query", "invalid");
    };
    let lang = match lang(&params) {
        Ok(l) => l,
        Err(r) => return r,
    };
    let category = match params.get("category").map(|v| Uuid::parse_str(v)) {
        None => return validation_failed("category", "required"),
        Some(Err(_)) => return validation_failed("category", "invalid"),
        Some(Ok(id)) => id,
    };
    let after = match params.get("cursor") {
        None => None,
        Some(text) => match Cursor::decode(text)
            .and_then(|c| Some((i32::try_from(c.sort_key).ok()?, Uuid::from_bytes(c.id))))
        {
            Some(after) => Some(after),
            None => return validation_failed("cursor", "invalid"),
        },
    };
    match store::category_exists(&state.pool, state.db_timeout, category).await {
        Ok(true) => {}
        Ok(false) => return not_found(),
        Err(e) => return unavailable(e),
    }
    let mut rows = match store::list_products(
        &state.pool,
        state.db_timeout,
        category,
        lang,
        after,
        PAGE_SIZE + 1,
    )
    .await
    {
        Ok(rows) => rows,
        Err(e) => return unavailable(e),
    };
    let has_more = rows.len() > PAGE_SIZE as usize;
    rows.truncate(PAGE_SIZE as usize);
    let next_cursor = match rows.last() {
        Some(last) if has_more => Value::String(
            Cursor {
                sort_key: i64::from(last.sort_order),
                id: last.id.into_bytes(),
            }
            .encode(),
        ),
        _ => Value::Null,
    };
    let items: Vec<Value> = rows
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
