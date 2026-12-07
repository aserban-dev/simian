//! Story 4-2 (FR-8, AD-5): the `AuthUser` extractor and `/me` through the HTTP surface
//! with an in-memory key source and account store. No database, no network.

mod support;

use std::sync::Arc;

use axum::http::StatusCode;
use serde_json::json;
use support::auth::*;

fn setup() -> (
    simian_api::AppState,
    Arc<MemoryAccounts>,
    Arc<simian_integrations::firebase::testkit::MemoryKeySource>,
) {
    let accounts = Arc::new(MemoryAccounts::default());
    let src = source();
    let state = state(dead_pool(), auth(src.clone(), accounts.clone()));
    (state, accounts, src)
}

#[tokio::test]
async fn story_4_2_ac1_first_and_repeat_call_return_me_with_one_row() {
    let (state, accounts, _) = setup();
    let t = token("uid-1");
    let first = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(first.status, StatusCode::OK);
    assert_contract("/me", "get", &first);
    assert_eq!(
        first.body,
        json!({
            "display_name": "Ada Example",
            "email": "ada@example.test",
            "avatar_url": "https://img.example.test/ada.png",
            "language": "en",
            "currency": "EUR",
            "notifications_enabled": false,
        })
    );
    let second = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(second.body, first.body);
    assert_eq!(accounts.rows(), 1);
}

#[tokio::test]
async fn story_4_2_ac2_missing_or_non_bearer_header_is_401() {
    let (state, accounts, _) = setup();
    assert_unauthenticated(&call(&state, "GET", "/me", None, None).await);
    for h in [
        "Basic dXNlcjpwYXNz",
        "Bearer",
        "Bearer ",
        "token abc",
        "Bearer a.b.c",
    ] {
        assert_unauthenticated(&call(&state, "GET", "/me", Some(h), None).await);
    }
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_2_ac2_bad_signature_alg_kid_and_claims_are_401() {
    let (state, accounts, _) = setup();
    let ok = claims("uid-1");
    let tokens = [
        keys().other.sign(&header(KID), &ok),
        keys()
            .signer
            .sign(&json!({"alg": "HS256", "kid": KID}), &ok),
        keys().signer.sign(&json!({"alg": "RS256"}), &ok),
        keys().signer.sign(&header("unknown-kid"), &ok),
        keys().signer.sign(&header(KID), &{
            let mut c = ok.clone();
            c["iss"] = json!("https://securetoken.google.com/other");
            c
        }),
        keys().signer.sign(&header(KID), &{
            let mut c = ok.clone();
            c["aud"] = json!("other");
            c
        }),
        keys().signer.sign(&header(KID), &{
            let mut c = ok.clone();
            c["sub"] = json!("");
            c
        }),
        keys().signer.sign(&header(KID), &{
            let mut c = ok.clone();
            c["exp"] = json!(NOW);
            c
        }),
        keys().signer.sign(&header(KID), &{
            let mut c = ok.clone();
            c["iat"] = json!(NOW + 1);
            c
        }),
    ];
    for t in tokens {
        assert_unauthenticated(&call_bearer(&state, "GET", "/me", &t, None).await);
    }
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_2_ac3_rotated_key_is_accepted_after_one_refetch() {
    let (state, _, src) = setup();
    call_bearer(&state, "GET", "/me", &token("uid-1"), None).await;
    assert_eq!(src.fetches(), 1);
    let mut set = simian_integrations::firebase::KeySet {
        max_age: std::time::Duration::from_secs(3600),
        ..Default::default()
    };
    set.keys.insert("kid-2".into(), keys().other.public());
    set.keys.insert(KID.into(), keys().signer.public());
    src.set(set);
    let t = keys().other.sign(&header("kid-2"), &claims("uid-2"));
    let reply = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(reply.status, StatusCode::OK);
    assert_eq!(src.fetches(), 2);
}

#[tokio::test]
async fn story_4_2_ac2_deleted_user_is_401_and_no_row() {
    let (state, accounts, _) = setup();
    accounts.mark_deleted(marker_key().marker("uid-gone"));
    let reply = call_bearer(&state, "GET", "/me", &token("uid-gone"), None).await;
    assert_unauthenticated(&reply);
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_2_ac2_unconfigured_auth_fails_closed() {
    let state = state(dead_pool(), Default::default());
    assert_unauthenticated(&call_bearer(&state, "GET", "/me", &token("uid-1"), None).await);
    assert_unauthenticated(&call_bearer(&state, "PATCH", "/me", &token("uid-1"), Some("{}")).await);
}

#[tokio::test]
async fn story_4_2_ac4_patch_updates_one_field_and_rejects_bad_bodies() {
    let (state, accounts, _) = setup();
    let t = token("uid-1");
    let ok = call_bearer(&state, "PATCH", "/me", &t, Some(r#"{"currency":"USD"}"#)).await;
    assert_eq!(ok.status, StatusCode::OK);
    assert_contract("/me", "patch", &ok);
    assert_eq!(ok.body["currency"], "USD");
    assert_eq!(ok.body["language"], "en");
    assert_eq!(ok.body["email"], "ada@example.test");
    for bad in [
        "{}",
        r#"{"language":"fr"}"#,
        r#"{"currency":"JPY"}"#,
        r#"{"notifications_enabled":"yes"}"#,
        r#"{"email":"x@y.z"}"#,
        "[]",
        "not json",
    ] {
        let r = call_bearer(&state, "PATCH", "/me", &t, Some(bad)).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(r.body["code"], "validation_failed");
        assert_contract("/me", "patch", &r);
    }
    let after = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(after.body["currency"], "USD");
    assert_eq!(accounts.rows(), 1);
}

#[tokio::test]
async fn story_4_2_ac2_patch_without_token_is_401() {
    let (state, accounts, _) = setup();
    let r = call(&state, "PATCH", "/me", None, Some(r#"{"currency":"USD"}"#)).await;
    assert_unauthenticated(&r);
    assert_eq!(accounts.rows(), 0);
}

#[tokio::test]
async fn story_4_2_ac4_public_routes_need_no_token() {
    let (state, _, _) = setup();
    for uri in ["/healthz", "/currencies", "/config"] {
        let r = call(&state, "GET", uri, None, None).await;
        assert_ne!(r.status, StatusCode::UNAUTHORIZED, "{uri}");
    }
}
