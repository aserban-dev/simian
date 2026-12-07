//! Story 4-3 test harness: App Check tokens signed by test-generated keys (never
//! committed), an in-memory App Check key source and an enforced `Integrity`.
#![allow(dead_code)]

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Value, json};
use simian_api::AppState;
use simian_api::integrity::Integrity;
use simian_integrations::appcheck::AppCheckVerifier;
use simian_integrations::firebase::KeySet;
use simian_integrations::firebase::testkit::{MemoryKeySource, TestKey};

use super::auth::{NOW, Reply, assert_contract};

pub const NUMBER: &str = "123456789012";
pub const APP: &str = "1:123456789012:android:abc123";
pub const AC_KID: &str = "ac-kid-1";

pub struct Keys {
    pub signer: TestKey,
    pub other: TestKey,
}

pub fn keys() -> &'static Keys {
    static K: OnceLock<Keys> = OnceLock::new();
    K.get_or_init(|| Keys {
        signer: TestKey::generate(),
        other: TestKey::generate(),
    })
}

pub fn source() -> Arc<MemoryKeySource> {
    let mut set = KeySet {
        max_age: Duration::from_secs(3600),
        ..Default::default()
    };
    set.keys.insert(AC_KID.to_owned(), keys().signer.public());
    Arc::new(MemoryKeySource::new(set))
}

pub fn claims() -> Value {
    json!({
        "iss": format!("https://firebaseappcheck.googleapis.com/{NUMBER}"),
        "aud": [format!("projects/{NUMBER}"), "projects/demo-project"],
        "sub": APP,
        "iat": NOW - 10,
        "exp": NOW + 3600,
    })
}

pub fn header(kid: &str) -> Value {
    json!({"alg": "RS256", "kid": kid, "typ": "JWT"})
}

/// A valid App Check token for [`APP`].
pub fn token() -> String {
    keys().signer.sign(&header(AC_KID), &claims())
}

/// A token signed by the served key with `field` replaced by `value`.
pub fn token_with(field: &str, value: Value) -> String {
    let mut c = claims();
    c[field] = value;
    keys().signer.sign(&header(AC_KID), &c)
}

/// Configured, with the register rows treated as approved (the flag decides).
pub fn integrity() -> Integrity {
    Integrity {
        verifier: Some(Arc::new(AppCheckVerifier::new(
            NUMBER,
            vec![APP.to_owned()],
            source(),
        ))),
        rows_approved: true,
        clock: Arc::new(|| NOW),
    }
}

/// `state` with `integrity` in place of its own.
pub fn with_integrity(state: AppState, integrity: Integrity) -> AppState {
    AppState { integrity, ..state }
}

pub fn assert_integrity_required(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED, "{:?}", reply.body);
    assert_eq!(reply.body["code"], "integrity_required");
    assert_contract("/me", "get", reply);
}
