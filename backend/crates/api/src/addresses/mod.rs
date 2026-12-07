//! `/me/addresses` (story 5-3, FR-33, AD-10, NFR-S4): list, create, edit and delete the
//! caller's delivery addresses through [`AuthUser`]. An address is geocoded exactly
//! once on create and on an edit of an address field, never on a read; nothing is
//! written when geocoding fails. Another user's or an unknown id is 404 `not_found`.
//! Logs carry only an event and a stable `error_code`, never address text, coordinates
//! or ids (C-9).

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use simian_domain::address::{
    AddressPatch, FieldErrors, GeoPoint, GeocodeError, GeocodeQuery, validate_create,
    validate_patch,
};
use simian_store::StoreError;
use simian_store::addresses::{self, Address, Relocation};
use tracing::warn;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::{AppState, problem, validation_failed, validation_failed_fields};

fn body_json(a: &Address) -> Value {
    json!({
        "id": a.id.to_string(),
        "name": a.name,
        "street": a.street,
        "city": a.city,
        "postcode": a.postcode,
        "country": a.country,
        "is_default": a.is_default,
        "location": {"lat": a.location.lat(), "lng": a.location.lng()},
    })
}

fn unavailable() -> Response {
    problem(
        StatusCode::SERVICE_UNAVAILABLE,
        "unavailable",
        "Service Unavailable",
    )
}

fn not_found() -> Response {
    problem(StatusCode::NOT_FOUND, "not_found", "Not Found")
}

fn store_failed(e: StoreError) -> Response {
    warn!(event = "address_store_failed", error_code = e.code());
    unavailable()
}

/// The user row vanished after the extractor ran (account deleted meanwhile).
fn gone() -> Response {
    problem(StatusCode::UNAUTHORIZED, "unauthenticated", "Unauthorized")
}

fn invalid(errors: FieldErrors) -> Response {
    validation_failed_fields(json!(errors))
}

/// The body as a JSON object; anything else is a 400.
fn object(body: &[u8]) -> Result<serde_json::Map<String, Value>, Response> {
    match serde_json::from_slice(body) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err(validation_failed("body", "must be a JSON object")),
    }
}

/// Geocodes once; the error is the 422 or 503 response.
async fn geocode(state: &AppState, query: &GeocodeQuery) -> Result<GeoPoint, Response> {
    let Some(geocoder) = &state.geocoder else {
        warn!(
            event = "address_geocode_failed",
            error_code = "geocoding_not_configured"
        );
        return Err(unavailable());
    };
    match geocoder.geocode(query).await {
        Ok(point) => Ok(point),
        Err(GeocodeError::NoMatch) => Err(problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "geocode_no_match",
            "Unprocessable Entity",
        )),
        Err(e) => {
            warn!(event = "address_geocode_failed", error_code = e.code());
            Err(unavailable())
        }
    }
}

pub async fn list_addresses(State(state): State<AppState>, auth: AuthUser) -> Response {
    match addresses::list(&state.pool, state.db_timeout, auth.user_id).await {
        Ok(items) => {
            Json(json!({"items": items.iter().map(body_json).collect::<Vec<_>>()})).into_response()
        }
        Err(e) => store_failed(e),
    }
}

pub async fn create_address(
    State(state): State<AppState>,
    auth: AuthUser,
    body: Bytes,
) -> Response {
    let map = match object(&body) {
        Ok(m) => m,
        Err(r) => return r,
    };
    let new = match validate_create(&map) {
        Ok(n) => n,
        Err(errors) => return invalid(errors),
    };
    let location = match geocode(&state, &new.query).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match addresses::create(&state.pool, state.db_timeout, auth.user_id, &new, location).await {
        Ok(Some(a)) => (StatusCode::CREATED, Json(body_json(&a))).into_response(),
        Ok(None) => gone(),
        Err(e) => store_failed(e),
    }
}

pub async fn update_address(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    body: Bytes,
) -> Response {
    let Ok(id) = Uuid::parse_str(&id) else {
        return not_found();
    };
    let map = match object(&body) {
        Ok(m) => m,
        Err(r) => return r,
    };
    let patch: AddressPatch = match validate_patch(&map) {
        Ok(p) => p,
        Err(errors) => return invalid(errors),
    };
    let t = state.db_timeout;
    // Ownership first: an unknown or foreign id never reaches the geocoder.
    let stored = match addresses::get(&state.pool, t, auth.user_id, id).await {
        Ok(Some(a)) => a,
        Ok(None) => return not_found(),
        Err(e) => return store_failed(e),
    };
    let merged = patch.needs_geocode().then(|| patch.merge(&stored.query()));
    let relocation = match &merged {
        Some(text) => match geocode(&state, text).await {
            Ok(location) => Some(Relocation { text, location }),
            Err(r) => return r,
        },
        None => None,
    };
    match addresses::update(
        &state.pool,
        t,
        auth.user_id,
        id,
        patch.name.as_deref(),
        relocation,
        patch.is_default,
    )
    .await
    {
        Ok(Some(a)) => Json(body_json(&a)).into_response(),
        Ok(None) => not_found(),
        Err(e) => store_failed(e),
    }
}

pub async fn delete_address(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Response {
    let Ok(id) = Uuid::parse_str(&id) else {
        return not_found();
    };
    match addresses::delete(&state.pool, state.db_timeout, auth.user_id, id).await {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => not_found(),
        Err(e) => store_failed(e),
    }
}
