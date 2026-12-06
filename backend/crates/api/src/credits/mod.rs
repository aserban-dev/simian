//! Public `GET /credits` (story 10-2, FR-52.AC-1, FR-60.AC-4): one keyset page of the
//! attributed product images, with every distinct source and licence on each page.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use simian_domain::catalogue::{Cursor, PAGE_SIZE};
use simian_store::StoreError;
use simian_store::catalogue as store;
use tracing::warn;
use uuid::Uuid;

use crate::{AppState, problem, validation_failed};

type Params = Result<Query<HashMap<String, String>>, axum::extract::rejection::QueryRejection>;

fn unavailable(e: StoreError) -> Response {
    warn!(event = "credits_read_failed", error_code = e.code());
    problem(
        StatusCode::SERVICE_UNAVAILABLE,
        "unavailable",
        "Service Unavailable",
    )
}

/// One page of image credits. The cursor is the domain `Cursor` with `sort_key` =
/// the image's `sort_order` and `id` = its `product_id`.
pub async fn list_credits(State(state): State<AppState>, params: Params) -> Response {
    let Ok(Query(params)) = params else {
        return validation_failed("query", "invalid");
    };
    let after = match params.get("cursor") {
        None => None,
        Some(text) => match Cursor::decode(text)
            .and_then(|c| Some((Uuid::from_bytes(c.id), i32::try_from(c.sort_key).ok()?)))
        {
            Some(after) => Some(after),
            None => return validation_failed("cursor", "invalid"),
        },
    };
    let sources = match store::list_credit_sources(&state.pool, state.db_timeout).await {
        Ok(rows) => rows,
        Err(e) => return unavailable(e),
    };
    let mut rows =
        match store::list_credits(&state.pool, state.db_timeout, after, PAGE_SIZE + 1).await {
            Ok(rows) => rows,
            Err(e) => return unavailable(e),
        };
    let has_more = rows.len() > PAGE_SIZE as usize;
    rows.truncate(PAGE_SIZE as usize);
    let next_cursor = match rows.last() {
        Some(last) if has_more => Value::String(
            Cursor {
                sort_key: i64::from(last.sort_order),
                id: last.product_id.into_bytes(),
            }
            .encode(),
        ),
        _ => Value::Null,
    };
    let sources: Vec<Value> = sources
        .into_iter()
        .map(|s| json!({"source": s.source, "license": s.license}))
        .collect();
    let items: Vec<Value> = rows
        .into_iter()
        .map(|r| {
            json!({
                "source": r.source,
                "license": r.license,
                "creator_name": r.creator_name,
                "source_url": r.source_url,
            })
        })
        .collect();
    Json(json!({"sources": sources, "items": items, "next_cursor": next_cursor})).into_response()
}
