//! Story 4-3 QA (Eufrosina): edge cases of the App Check layer through HTTP (epics.md
//! Story 4.3 AC-1..AC-3, AD-13, FR-54.AC-2). In-memory key sources and account store;
//! no database, no network, injected clock (T-2, T-3, T-5).

mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::json;
use simian_api::ROUTES;
use simian_api::config::flags::FlagsCache;
use simian_api::integrity::Integrity;
use simian_domain::flags::Flags;
use simian_integrations::appcheck::AppCheckVerifier;
use support::appcheck::{self as ac, assert_integrity_required, with_integrity};
use support::auth::{self, MemoryAccounts, Reply, assert_contract, call_with, dead_pool};

fn bearer() -> String {
    format!("Bearer {}", auth::token("uid-qa-ac"))
}

fn enforced() -> (simian_api::AppState, Arc<MemoryAccounts>) {
    let accounts = Arc::new(MemoryAccounts::default());
    let state = auth::state(dead_pool(), auth::auth(auth::source(), accounts.clone()));
    (with_integrity(state, ac::integrity()), accounts)
}

fn with_flag(state: simian_api::AppState, on: bool) -> simian_api::AppState {
    let (flags, dropped) = Flags::from_rows([("integrity.enabled".to_owned(), json!(on))]);
    assert_eq!(dropped, 0);
    simian_api::AppState {
        flags: FlagsCache::from(flags),
        ..state
    }
}

async fn me(state: &simian_api::AppState, appcheck: Option<&str>) -> Reply {
    call_with(state, "GET", "/me", Some(&bearer()), appcheck, None).await
}

async fn patch_me(state: &simian_api::AppState, appcheck: Option<&str>, body: &str) -> Reply {
    call_with(state, "PATCH", "/me", Some(&bearer()), appcheck, Some(body)).await
}

#[tokio::test]
async fn story_4_3_ac1_token_for_another_environment_is_integrity_required() {
    // The layer is configured per environment: a token minted for another project's
    // app, signed with the same Google keys, is refused.
    let (state, accounts) = enforced();
    let other = "999999999999";
    let mut claims = ac::claims();
    claims["iss"] = json!(format!("https://firebaseappcheck.googleapis.com/{other}"));
    claims["aud"] = json!([format!("projects/{other}")]);
    claims["sub"] = json!(format!("1:{other}:android:abc123"));
    let token = ac::keys().signer.sign(&ac::header(ac::AC_KID), &claims);
    assert_integrity_required(&me(&state, Some(&token)).await);
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_3_ac1_only_the_configured_app_ids_pass() {
    // Two environments share the project but list different app ids.
    let accounts = Arc::new(MemoryAccounts::default());
    let state = auth::state(dead_pool(), auth::auth(auth::source(), accounts.clone()));
    let ios = "1:123456789012:ios:qa0001";
    let verifier = AppCheckVerifier::new(ac::NUMBER, vec![ios.to_owned()], ac::source());
    let state = with_integrity(
        state,
        Integrity {
            verifier: Some(Arc::new(verifier)),
            ..ac::integrity()
        },
    );
    assert_integrity_required(&me(&state, Some(&ac::token())).await);
    let r = me(&state, Some(&ac::token_with("sub", json!(ios)))).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
}

#[tokio::test]
async fn story_4_3_ac2_refused_patch_changes_nothing() {
    let (state, _) = enforced();
    let before = me(&state, Some(&ac::token())).await;
    assert_eq!(before.status, StatusCode::OK, "{:?}", before.body);
    let lang = before.body["language"].clone();
    let flipped = if lang == "es" { "en" } else { "es" };
    let body = format!(r#"{{"language":"{flipped}"}}"#);
    for bad in [None, Some("garbage")] {
        let r = patch_me(&state, bad, &body).await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED, "{:?}", r.body);
        assert_eq!(r.body["code"], "integrity_required");
        assert_contract("/me", "patch", &r);
    }
    let expired = ac::token_with("exp", json!(auth::NOW - 1));
    assert_integrity_required(&me(&state, Some(&expired)).await);
    let after = me(&state, Some(&ac::token())).await;
    assert_eq!(
        after.body["language"], lang,
        "rejected PATCH must not apply"
    );
}

#[tokio::test]
async fn story_4_3_ac2_problem_body_names_no_token_detail() {
    let (state, _) = enforced();
    let bad = ac::token_with("sub", json!("1:123456789012:ios:not-listed"));
    let r = me(&state, Some(&bad)).await;
    assert_integrity_required(&r);
    assert_eq!(
        r.content_type.as_deref(),
        Some("application/problem+json"),
        "{:?}",
        r.content_type
    );
    let text = r.body.to_string();
    for leak in [bad.as_str(), "not-listed", ac::NUMBER, "appcheck_"] {
        assert!(!text.contains(leak), "body leaks {leak}: {text}");
    }
}

#[tokio::test]
async fn story_4_3_ac2_public_reads_are_never_gated_even_with_a_bad_header() {
    // Enforced and configured; a public read with a junk or expired App Check header
    // is still answered by its handler, never 401 integrity_required.
    let (state, _) = enforced();
    let expired = ac::token_with("exp", json!(auth::NOW - 1));
    for route in ROUTES.iter().filter(|r| !r.secured) {
        let uri = route
            .path
            .replace("{id}", "00000000-0000-0000-0000-000000000000");
        for header in [Some("garbage"), Some(expired.as_str()), None] {
            let r = call_with(&state, route.method, &uri, None, header, None).await;
            assert_ne!(
                r.body["code"], "integrity_required",
                "{} {}",
                route.method, route.path
            );
            assert_ne!(
                r.status,
                StatusCode::UNAUTHORIZED,
                "{} {}",
                route.method,
                route.path
            );
        }
    }
}

#[tokio::test]
async fn story_4_3_ac3_flag_off_accepts_an_invalid_token_on_get_and_patch() {
    let (state, _) = enforced();
    let state = with_flag(state, false);
    let expired = ac::token_with("exp", json!(auth::NOW - 1));
    for bad in ["garbage", expired.as_str()] {
        let r = me(&state, Some(bad)).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        let r = patch_me(&state, Some(bad), r#"{"language":"es"}"#).await;
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
        assert_contract("/me", "patch", &r);
    }
}

#[tokio::test]
async fn story_4_3_ac3_flag_off_skips_key_fetch_failures() {
    // With the flag off the layer must not even try the keys: an unreachable JWKS
    // source does not turn into 503.
    let src = ac::source();
    src.set_failing(true);
    let accounts = Arc::new(MemoryAccounts::default());
    let state = auth::state(dead_pool(), auth::auth(auth::source(), accounts));
    let verifier = AppCheckVerifier::new(ac::NUMBER, vec![ac::APP.to_owned()], src);
    let state = with_integrity(
        state,
        Integrity {
            verifier: Some(Arc::new(verifier)),
            ..ac::integrity()
        },
    );
    let on = me(&state, Some(&ac::token())).await;
    assert_eq!(on.status, StatusCode::SERVICE_UNAVAILABLE, "{:?}", on.body);
    let off = me(&with_flag(state, false), Some(&ac::token())).await;
    assert_eq!(off.status, StatusCode::OK, "{:?}", off.body);
}

#[tokio::test]
async fn story_4_3_ac3_switching_the_flag_flips_enforcement_on_the_same_state() {
    let (state, _) = enforced();
    let on = with_flag(state.clone(), true);
    let off = with_flag(state, false);
    assert_integrity_required(&me(&on, None).await);
    assert_eq!(me(&off, None).await.status, StatusCode::OK);
    assert_integrity_required(&me(&on, None).await);
}
