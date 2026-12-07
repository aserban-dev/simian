//! `GET /me` and `PATCH /me` (story 4-2, FR-5, FR-7), served through [`AuthUser`].

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use simian_domain::account::{AccountError, PreferencesPatch, TokenError, User};
use tracing::warn;

use super::AuthUser;
use crate::{AppState, problem, validation_failed};

const LANGUAGES: [&str; 2] = ["en", "es"];
const CURRENCIES: [&str; 3] = ["EUR", "USD", "GBP"];

fn me(user: &User) -> Value {
    json!({
        "display_name": user.profile.display_name,
        "email": user.profile.email,
        "avatar_url": user.profile.avatar_url,
        "language": user.language,
        "currency": user.currency,
        "notifications_enabled": user.notifications_enabled,
    })
}

pub async fn get_me(auth: AuthUser) -> Response {
    Json(me(&auth.user)).into_response()
}

/// Parses and validates a `MePatch` body; the error is the 400 response.
fn parse_patch(body: &[u8]) -> Result<PreferencesPatch, Response> {
    let value: Value = serde_json::from_slice(body)
        .map_err(|_| validation_failed("body", "must be a JSON object"))?;
    let Value::Object(map) = value else {
        return Err(validation_failed("body", "must be a JSON object"));
    };
    if map.is_empty() {
        return Err(validation_failed("body", "send at least one field"));
    }
    let mut patch = PreferencesPatch::default();
    for (key, v) in &map {
        match key.as_str() {
            "language" => match v.as_str().filter(|s| LANGUAGES.contains(s)) {
                Some(s) => patch.language = Some(s.to_owned()),
                None => return Err(validation_failed("language", "must be en or es")),
            },
            "currency" => match v.as_str().filter(|s| CURRENCIES.contains(s)) {
                Some(s) => patch.currency = Some(s.to_owned()),
                None => {
                    return Err(validation_failed("currency", "must be EUR, USD or GBP"));
                }
            },
            "notifications_enabled" => match v.as_bool() {
                Some(b) => patch.notifications_enabled = Some(b),
                None => {
                    return Err(validation_failed(
                        "notifications_enabled",
                        "must be a boolean",
                    ));
                }
            },
            other => return Err(validation_failed(other, "unknown field")),
        }
    }
    Ok(patch)
}

pub async fn patch_me(State(state): State<AppState>, auth: AuthUser, body: Bytes) -> Response {
    let patch = match parse_patch(&body) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let Some(accounts) = &state.auth.accounts else {
        return problem(
            StatusCode::SERVICE_UNAVAILABLE,
            "unavailable",
            "Service Unavailable",
        );
    };
    match accounts.update_preferences(auth.user.id, &patch).await {
        Ok(user) => Json(me(&user)).into_response(),
        Err(AccountError::Deleted) => {
            warn!(
                event = "me_update_failed",
                error_code = TokenError::Deleted.code()
            );
            problem(StatusCode::UNAUTHORIZED, "unauthenticated", "Unauthorized")
        }
        Err(AccountError::Unavailable) => {
            warn!(event = "me_update_failed", error_code = "db_unavailable");
            problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "Service Unavailable",
            )
        }
    }
}
