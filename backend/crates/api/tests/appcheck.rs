//! Story 4-3 (epics.md Story 4.3 AC-1..AC-3, AD-13, ADR 0038, FR-54.AC-2): the App Check
//! layer on secured routes, through HTTP. In-memory key sources and account store; no
//! database, no network (T-2, T-3, T-5).

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::{Value, json};
use simian_api::ROUTES;
use simian_api::config::client::{APPROVED, ROWS_BY_KEY, client_config};
use simian_api::config::flags::FlagsCache;
use simian_api::integrity::Integrity;
use simian_domain::flags::Flags;
use simian_integrations::appcheck::AppCheckVerifier;
use support::appcheck::{self as ac, assert_integrity_required, with_integrity};
use support::auth::{self, MemoryAccounts, Reply, assert_contract, call_with, dead_pool};

fn bearer() -> String {
    format!("Bearer {}", auth::token("uid-ac-1"))
}

/// An enforced, configured state and its account store.
fn enforced() -> (simian_api::AppState, Arc<MemoryAccounts>) {
    let accounts = Arc::new(MemoryAccounts::default());
    let state = auth::state(dead_pool(), auth::auth(auth::source(), accounts.clone()));
    (with_integrity(state, ac::integrity()), accounts)
}

fn flags_with_integrity(on: bool) -> FlagsCache {
    let (flags, dropped) = Flags::from_rows([("integrity.enabled".to_owned(), json!(on))]);
    assert_eq!(dropped, 0);
    FlagsCache::from(flags)
}

async fn get_me(state: &simian_api::AppState, appcheck: Option<&str>) -> Reply {
    call_with(state, "GET", "/me", Some(&bearer()), appcheck, None).await
}

#[tokio::test]
async fn story_4_3_ac1_valid_app_check_token_reaches_the_handler() {
    let (state, accounts) = enforced();
    let r = get_me(&state, Some(&ac::token())).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_contract("/me", "get", &r);
    let r = call_with(
        &state,
        "PATCH",
        "/me",
        Some(&bearer()),
        Some(&ac::token()),
        Some(r#"{"language":"es"}"#),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    assert_contract("/me", "patch", &r);
    assert_eq!(accounts.rows(), 1);
}

#[tokio::test]
async fn story_4_3_ac2_missing_or_blank_header_is_integrity_required_and_handler_not_run() {
    let (state, accounts) = enforced();
    for header in [None, Some(""), Some("   ")] {
        assert_integrity_required(&get_me(&state, header).await);
        let r = call_with(
            &state,
            "PATCH",
            "/me",
            Some(&bearer()),
            header,
            Some(r#"{"language":"es"}"#),
        )
        .await;
        assert_eq!(r.status, StatusCode::UNAUTHORIZED);
        assert_eq!(r.body["code"], "integrity_required");
        assert_contract("/me", "patch", &r);
    }
    assert_eq!(accounts.rows(), 0, "AuthUser never ran");
}

#[tokio::test]
async fn story_4_3_ac2_bad_signature_unknown_kid_or_wrong_alg_is_refused() {
    let (state, accounts) = enforced();
    let k = ac::keys();
    let tokens = [
        k.other.sign(&ac::header(ac::AC_KID), &ac::claims()),
        k.signer.sign(&ac::header("unknown-kid"), &ac::claims()),
        k.signer
            .sign(&json!({"alg": "HS256", "kid": ac::AC_KID}), &ac::claims()),
        k.signer.sign(&json!({"alg": "RS256"}), &ac::claims()),
        "not-a-token".to_owned(),
    ];
    for t in &tokens {
        assert_integrity_required(&get_me(&state, Some(t)).await);
    }
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_3_ac2_claim_failures_are_refused() {
    let (state, accounts) = enforced();
    let tokens = [
        ac::token_with("iss", json!("https://firebaseappcheck.googleapis.com/999")),
        ac::token_with("aud", json!(format!("projects/{}", ac::NUMBER))),
        ac::token_with("aud", json!(["projects/999"])),
        ac::token_with("sub", json!("1:123456789012:ios:not-listed")),
        ac::token_with("exp", json!(auth::NOW)),
        ac::token_with("exp", json!(auth::NOW - 60)),
    ];
    for t in &tokens {
        assert_integrity_required(&get_me(&state, Some(t)).await);
    }
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_3_ac2_enforced_but_not_configured_fails_closed() {
    let (state, accounts) = enforced();
    let state = with_integrity(
        state,
        Integrity {
            verifier: None,
            ..ac::integrity()
        },
    );
    assert_integrity_required(&get_me(&state, Some(&ac::token())).await);
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_3_ac3_flag_off_is_not_enforced() {
    let (state, _) = enforced();
    let state = simian_api::AppState {
        flags: flags_with_integrity(false),
        ..state
    };
    let r = get_me(&state, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
    // Off and unconfigured is also not enforced.
    let state = with_integrity(
        state,
        Integrity {
            verifier: None,
            ..ac::integrity()
        },
    );
    assert_eq!(get_me(&state, None).await.status, StatusCode::OK);
}

#[tokio::test]
async fn story_4_3_ac3_rows_not_approved_is_not_enforced() {
    let (state, _) = enforced();
    let state = with_integrity(
        simian_api::AppState {
            flags: flags_with_integrity(true),
            ..state
        },
        Integrity {
            rows_approved: false,
            ..ac::integrity()
        },
    );
    let r = get_me(&state, None).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.body);
}

#[test]
fn story_4_3_ac3_enforced_equals_the_switch_get_config_serves() {
    let integrity = Integrity::default();
    for on in [true, false] {
        let flags = flags_with_integrity(on).snapshot();
        let served = client_config(&flags, &ROWS_BY_KEY, &APPROVED);
        assert_eq!(
            served["integrity"]["enabled"],
            Value::Bool(integrity.enforced(&flags)),
            "flag {on}"
        );
        for approved in [true, false] {
            let rows = Integrity {
                rows_approved: approved,
                ..Integrity::default()
            };
            assert_eq!(rows.enforced(&flags), on && approved);
        }
    }
    // Default flags: `integrity.enabled` defaults on, so only the register decides.
    let flags = Flags::default();
    let served = client_config(&flags, &ROWS_BY_KEY, &APPROVED);
    assert_eq!(
        served["integrity"]["enabled"],
        Value::Bool(integrity.enforced(&flags))
    );
}

#[tokio::test]
async fn story_4_3_ac2_layer_runs_before_auth() {
    let (state, _) = enforced();
    // Neither token: App Check answers first.
    let r = call_with(&state, "GET", "/me", None, None, None).await;
    assert_integrity_required(&r);
    // A good App Check token without a Bearer reaches AuthUser.
    let r = call_with(&state, "GET", "/me", None, Some(&ac::token()), None).await;
    auth::assert_unauthenticated(&r);
}

#[tokio::test]
async fn story_4_3_ac3_public_routes_never_pass_through_the_layer() {
    let (state, _) = enforced();
    let state = with_integrity(
        state,
        Integrity {
            verifier: None,
            ..ac::integrity()
        },
    );
    for route in ROUTES.iter().filter(|r| !r.secured) {
        let uri = route
            .path
            .replace("{id}", "00000000-0000-0000-0000-000000000000");
        let r = call_with(&state, route.method, &uri, None, None, None).await;
        assert_ne!(
            r.status,
            StatusCode::UNAUTHORIZED,
            "{} {}",
            route.method,
            route.path
        );
    }
}

/// (METHOD, path) of every contract operation with a non-empty `security`.
fn contract_secured(doc: &Value) -> BTreeSet<(String, String)> {
    let root = doc.get("security");
    let mut out = BTreeSet::new();
    for (path, item) in doc["paths"].as_object().expect("paths") {
        for (method, op) in item.as_object().expect("path item") {
            let Some(security) = op.get("security").or(root) else {
                continue;
            };
            if security.as_array().is_some_and(|s| !s.is_empty()) {
                out.insert((method.to_uppercase(), path.clone()));
            }
        }
    }
    out
}

#[test]
fn story_4_3_routes_secured_equals_contract_security() {
    let doc = support::contract();
    let secured = contract_secured(&doc);
    for route in ROUTES {
        let key = (route.method.to_owned(), route.path.to_owned());
        assert_eq!(
            route.secured,
            secured.contains(&key),
            "{} {}: ROUTES.secured disagrees with the contract's security",
            route.method,
            route.path
        );
    }
    assert!(
        ROUTES.iter().any(|r| r.secured),
        "GET|PATCH /me are secured"
    );
}

#[tokio::test]
async fn story_4_3_ac2_keys_unavailable_is_503_unavailable() {
    // ADR 0040: with `appcheck_jwks` off (or its fetch failing) while integrity is on,
    // secured routes answer 503 `unavailable`, not a client-integrity 401.
    let src = ac::source();
    src.set_failing(true);
    let accounts = Arc::new(MemoryAccounts::default());
    let state = auth::state(dead_pool(), auth::auth(auth::source(), accounts.clone()));
    let verifier = AppCheckVerifier::new(ac::NUMBER, vec![ac::APP.to_owned()], src);
    let state = with_integrity(
        state,
        Integrity {
            verifier: Some(Arc::new(verifier)),
            ..ac::integrity()
        },
    );
    let r = get_me(&state, Some(&ac::token())).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE, "{:?}", r.body);
    assert_eq!(r.body["code"], "unavailable");
    assert_contract("/me", "get", &r);
    assert_eq!(accounts.rows(), 0, "handler not run");
}

#[test]
fn story_4_3_ac3_from_register_enforces_exactly_when_get_config_serves_true() {
    let rows: BTreeMap<String, Vec<String>> = [(
        "integrity.enabled".to_owned(),
        vec!["row_a".to_owned(), "row_b".to_owned()],
    )]
    .into();
    let all: BTreeSet<String> = ["row_a".to_owned(), "row_b".to_owned()].into();
    let some: BTreeSet<String> = ["row_a".to_owned()].into();
    for on in [true, false] {
        let flags = flags_with_integrity(on).snapshot();
        for approved in [&all, &some] {
            let served = client_config(&flags, &rows, approved);
            assert_eq!(
                served["integrity"]["enabled"],
                Value::Bool(Integrity::from_register(&rows, approved).enforced(&flags)),
                "flag {on}"
            );
        }
        assert_eq!(Integrity::from_register(&rows, &all).enforced(&flags), on);
        assert!(!Integrity::from_register(&rows, &some).enforced(&flags));
    }
}
