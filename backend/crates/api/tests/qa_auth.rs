//! Story 4-2 QA (FR-2.AC-3, FR-8.AC-2, FR-8.AC-4, AD-5): the route-wide auth matrix
//! read from the contract, the store-unavailable path and fail-closed key fetches.
//! In-memory key source and account store; no database, no network.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::http::StatusCode;
use serde_json::Value;
use simian_domain::account::{
    AccountError, AccountFuture, AccountStore, PreferencesPatch, ProviderProfile, User,
};
use support::auth::*;

/// `MemoryAccounts` whose calls can be made to fail with a chosen error.
#[derive(Default)]
struct Faulty {
    inner: MemoryAccounts,
    provision_down: AtomicBool,
    update_down: AtomicBool,
    update_gone: AtomicBool,
}

impl AccountStore for Faulty {
    fn provision<'a>(
        &'a self,
        uid: &'a str,
        marker: &'a [u8; 32],
        profile: &'a ProviderProfile,
    ) -> AccountFuture<'a, User> {
        if self.provision_down.load(Ordering::SeqCst) {
            return Box::pin(async { Err(AccountError::Unavailable) });
        }
        self.inner.provision(uid, marker, profile)
    }

    fn update_preferences<'a>(
        &'a self,
        user_id: [u8; 16],
        patch: &'a PreferencesPatch,
    ) -> AccountFuture<'a, User> {
        if self.update_down.load(Ordering::SeqCst) {
            return Box::pin(async { Err(AccountError::Unavailable) });
        }
        if self.update_gone.load(Ordering::SeqCst) {
            return Box::pin(async { Err(AccountError::Deleted) });
        }
        self.inner.update_preferences(user_id, patch)
    }
}

fn faulty_state() -> (simian_api::AppState, Arc<Faulty>) {
    let store = Arc::new(Faulty::default());
    (state(dead_pool(), auth(source(), store.clone())), store)
}

/// Whether the contract secures `method path` (operation `security`, else the root's).
fn secured(doc: &Value, method: &str, path: &str) -> bool {
    let op = &doc["paths"][path][method.to_ascii_lowercase()];
    assert!(op.is_object(), "{method} {path} is not in the contract");
    let sec = op.get("security").unwrap_or(&doc["security"]);
    sec.as_array().is_some_and(|a| !a.is_empty())
}

/// A concrete URI for a path template.
fn concrete(path: &str) -> String {
    path.replace("{id}", "00000000-0000-0000-0000-000000000001")
}

#[tokio::test]
async fn story_4_2_ac5_every_secured_route_is_401_without_a_valid_token() {
    let (state, store) = faulty_state();
    let doc = support::contract();
    let mut seen = 0;
    for r in simian_api::ROUTES {
        if !secured(&doc, r.method, r.path) {
            continue;
        }
        seen += 1;
        let uri = concrete(r.path);
        let body = (r.method != "GET").then_some(r#"{"currency":"USD"}"#);
        for header in [None, Some("Bearer not-a-jwt"), Some("Basic eDp5")] {
            let reply = call(&state, r.method, &uri, header, body).await;
            assert_eq!(
                reply.status,
                StatusCode::UNAUTHORIZED,
                "{} {uri} {header:?}",
                r.method
            );
            assert_eq!(reply.body["code"], "unauthenticated");
        }
        let forged = keys().other.sign(&header(KID), &claims("uid-x"));
        let reply = call_bearer(&state, r.method, &uri, &forged, body).await;
        assert_eq!(
            reply.status,
            StatusCode::UNAUTHORIZED,
            "{} {uri} forged",
            r.method
        );
    }
    assert!(seen >= 2, "GET and PATCH /me are secured");
    assert_eq!(store.inner.rows(), 0);
}

#[tokio::test]
async fn story_4_2_ac5_public_routes_never_answer_401_with_or_without_a_token() {
    let (state, store) = faulty_state();
    let doc = support::contract();
    let mut seen = Vec::new();
    for r in simian_api::ROUTES {
        // Probes are operational, not part of the public product contract.
        if doc["paths"].get(r.path).is_none() || secured(&doc, r.method, r.path) {
            continue;
        }
        let uri = concrete(r.path);
        for header in [None, Some("Bearer not-a-jwt")] {
            let reply = call(&state, r.method, &uri, header, None).await;
            assert_ne!(
                reply.status,
                StatusCode::UNAUTHORIZED,
                "{} {uri} {header:?}",
                r.method
            );
        }
        seen.push(r.path);
    }
    for p in [
        "/categories",
        "/products",
        "/products/{id}",
        "/credits",
        "/currencies",
        "/config",
    ] {
        assert!(seen.contains(&p), "{p} must be public (FR-8.AC-4)");
    }
    assert_eq!(store.inner.rows(), 0, "a public call provisions nothing");
}

#[tokio::test]
async fn story_4_2_ac2_key_fetch_failure_is_401_and_stores_nothing() {
    let store = Arc::new(Faulty::default());
    let src = source();
    src.set_failing(true);
    let state = state(dead_pool(), auth(src.clone(), store.clone()));
    let reply = call_bearer(&state, "GET", "/me", &token("uid-1"), None).await;
    assert_unauthenticated(&reply);
    assert_eq!(src.fetches(), 1);
    assert_eq!(store.inner.rows(), 0);
}

#[tokio::test]
async fn story_4_2_ac4_store_unavailable_is_503_problem_not_401() {
    let (state, store) = faulty_state();
    store.provision_down.store(true, Ordering::SeqCst);
    let t = token("uid-1");
    let get = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(get.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(get.body["code"], "unavailable");
    assert_contract("/me", "get", &get);
    let patch = call_bearer(&state, "PATCH", "/me", &t, Some(r#"{"language":"es"}"#)).await;
    assert_eq!(patch.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_contract("/me", "patch", &patch);
    assert_eq!(store.inner.rows(), 0);
}

#[tokio::test]
async fn story_4_2_ac4_patch_when_update_store_is_down_is_503() {
    let (state, store) = faulty_state();
    store.update_down.store(true, Ordering::SeqCst);
    let t = token("uid-1");
    let r = call_bearer(&state, "PATCH", "/me", &t, Some(r#"{"currency":"GBP"}"#)).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.body["code"], "unavailable");
    assert_contract("/me", "patch", &r);
    store.update_down.store(false, Ordering::SeqCst);
    let after = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(after.body["currency"], "EUR", "nothing was changed");
}

#[tokio::test]
async fn story_4_2_ac2_patch_after_row_deleted_is_401() {
    let (state, store) = faulty_state();
    store.update_gone.store(true, Ordering::SeqCst);
    let r = call_bearer(
        &state,
        "PATCH",
        "/me",
        &token("uid-1"),
        Some(r#"{"currency":"GBP"}"#),
    )
    .await;
    assert_unauthenticated(&r);
}

#[tokio::test]
async fn story_4_2_ac4_me_body_carries_no_user_id_or_uid() {
    let (state, _) = faulty_state();
    let r = call_bearer(&state, "GET", "/me", &token("uid-visible"), None).await;
    assert_eq!(r.status, StatusCode::OK);
    let text = r.body.to_string();
    assert!(!text.contains("uid-visible"));
    for k in ["id", "user_id", "firebase_uid", "uid", "sub"] {
        assert!(r.body.get(k).is_none(), "Me must not carry {k}");
    }
}
