//! Story 4-3 (AD-13, FR-54.AC-2): startup builds the App Check verifier from
//! `SIMIAN_FIREBASE_PROJECT_NUMBER` and `SIMIAN_APPCHECK_APP_IDS`, and fails closed
//! without them. Needs `DATABASE_URL` (`#[sqlx::test]`, C-B1); keys and clock are
//! injected, no network (T-2, T-3, T-5).

mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use support::appcheck as ac;
use support::auth::{self, NOW, PROJECT, assert_contract, call_with};

fn config(url: &str, number: bool, app_ids: bool) -> simian_api::config::Config {
    let key = "cd".repeat(32);
    simian_api::config::Config::from_lookup(|k| match k {
        "SIMIAN_DATABASE_URL" => Some(url.to_owned()),
        "SIMIAN_FIREBASE_PROJECT_ID" => Some(PROJECT.to_owned()),
        "SIMIAN_MARKER_KEY" => Some(key.clone()),
        "SIMIAN_FIREBASE_PROJECT_NUMBER" if number => Some(ac::NUMBER.to_owned()),
        "SIMIAN_APPCHECK_APP_IDS" if app_ids => Some(format!("other-app, {}", ac::APP)),
        _ => None,
    })
    .expect("config")
}

/// Starts the API like `main` does, with injected key sources, enforcement forced on
/// (rows treated as approved) and a fixed clock.
async fn start(url: &str, number: bool, app_ids: bool) -> simian_api::AppState {
    let state = simian_api::prepare_with_sources(
        &config(url, number, app_ids),
        Some(auth::source()),
        Some(ac::source()),
    )
    .await
    .expect("startup");
    simian_api::AppState {
        auth: simian_api::auth::Auth {
            clock: Arc::new(|| NOW),
            ..state.auth
        },
        integrity: simian_api::integrity::Integrity {
            rows_approved: true,
            clock: Arc::new(|| NOW),
            ..state.integrity
        },
        ..state
    }
}

#[sqlx::test(migrations = false)]
async fn story_4_3_ac1_startup_wires_app_check_from_simian_variables(
    _opts: PgPoolOptions,
    connect: PgConnectOptions,
) {
    use sqlx::ConnectOptions;
    let url = connect.to_url_lossy().to_string();
    let bearer = format!("Bearer {}", auth::token("uid-ac-start"));

    let on = start(&url, true, true).await;
    let r = call_with(&on, "GET", "/me", Some(&bearer), Some(&ac::token()), None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_contract("/me", "get", &r);
    let r = call_with(&on, "GET", "/me", Some(&bearer), None, None).await;
    ac::assert_integrity_required(&r);

    // Either variable missing: enforced requests fail closed, even with a valid token.
    for (number, app_ids) in [(false, true), (true, false)] {
        let off = start(&url, number, app_ids).await;
        let r = call_with(&off, "GET", "/me", Some(&bearer), Some(&ac::token()), None).await;
        ac::assert_integrity_required(&r);
    }
}
