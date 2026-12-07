//! Story 4-2 test harness: test-generated RSA keys (never committed), an in-memory
//! Firebase key source, an in-memory `AccountStore` for the no-database tests and
//! contract-validated `/me` requests.
#![allow(dead_code)]

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use simian_api::auth::{Auth, MarkerKey};
use simian_api::{AppState, app};
use simian_domain::account::{
    AccountError, AccountFuture, AccountStore, PreferencesPatch, ProviderProfile, User,
};
use simian_integrations::firebase::testkit::{MemoryKeySource, TestKey};
use simian_integrations::firebase::{FirebaseVerifier, KeySet};
use tower::ServiceExt;

pub const PROJECT: &str = "demo-project";
pub const NOW: i64 = 1_800_000_000;
pub const KID: &str = "kid-1";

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

pub fn marker_key() -> MarkerKey {
    MarkerKey::from_hex(&"ab".repeat(32)).unwrap()
}

pub fn source() -> Arc<MemoryKeySource> {
    let mut set = KeySet {
        max_age: Duration::from_secs(3600),
        ..Default::default()
    };
    set.keys.insert(KID.to_owned(), keys().signer.public());
    Arc::new(MemoryKeySource::new(set))
}

pub fn claims(uid: &str) -> Value {
    json!({
        "iss": format!("https://securetoken.google.com/{PROJECT}"),
        "aud": PROJECT,
        "sub": uid,
        "iat": NOW - 10,
        "exp": NOW + 3000,
        "name": "Ada Example",
        "email": "ada@example.test",
        "picture": "https://img.example.test/ada.png",
    })
}

pub fn header(kid: &str) -> Value {
    json!({"alg": "RS256", "kid": kid, "typ": "JWT"})
}

/// A valid token for `uid`, signed by the key the source serves.
pub fn token(uid: &str) -> String {
    keys().signer.sign(&header(KID), &claims(uid))
}

pub fn auth(source: Arc<MemoryKeySource>, accounts: Arc<dyn AccountStore>) -> Auth {
    Auth {
        verifier: Some(Arc::new(FirebaseVerifier::new(PROJECT, source))),
        marker_key: Some(Arc::new(marker_key())),
        accounts: Some(accounts),
        clock: Arc::new(|| NOW),
        limiter: Default::default(),
    }
}

pub fn state(pool: simian_store::PgPool, auth: Auth) -> AppState {
    AppState {
        pool,
        db_timeout: Duration::from_secs(5),
        flags: Default::default(),
        auth,
        geocoder: None,
        // Not enforced whatever the register says, so approving the `firebase` row does
        // not turn these story 4-2 tests red; App Check tests use `with_integrity`.
        integrity: simian_api::integrity::Integrity {
            rows_approved: false,
            ..Default::default()
        },
    }
}

/// A pool that never connects, for tests that must not reach a database.
pub fn dead_pool() -> simian_store::PgPool {
    simian_store::connect(
        "postgres://simian@127.0.0.1:1/simian",
        Duration::from_millis(100),
    )
    .expect("valid url")
}

pub struct Reply {
    pub status: StatusCode,
    pub content_type: Option<String>,
    pub body: Value,
}

/// Sends one request. `authorization` is the whole header value.
pub async fn call(
    state: &AppState,
    method: &str,
    uri: &str,
    authorization: Option<&str>,
    body: Option<&str>,
) -> Reply {
    call_with(state, method, uri, authorization, None, body).await
}

/// [`call`] with an optional `X-Firebase-AppCheck` header value (story 4-3).
pub async fn call_with(
    state: &AppState,
    method: &str,
    uri: &str,
    authorization: Option<&str>,
    appcheck: Option<&str>,
    body: Option<&str>,
) -> Reply {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(a) = authorization {
        req = req.header("authorization", a);
    }
    if let Some(t) = appcheck {
        req = req.header("x-firebase-appcheck", t);
    }
    if body.is_some() {
        req = req.header("content-type", "application/json");
    }
    let req = req.body(Body::from(body.unwrap_or("").to_owned())).unwrap();
    let response = app(state.clone()).oneshot(req).await.unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get("content-type")
        .map(|v| v.to_str().unwrap().to_owned());
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Reply {
        status,
        content_type,
        body,
    }
}

pub async fn call_bearer(
    state: &AppState,
    method: &str,
    uri: &str,
    token: &str,
    body: Option<&str>,
) -> Reply {
    call(state, method, uri, Some(&format!("Bearer {token}")), body).await
}

/// Asserts `reply` matches the contract's schema for `method uri status`.
pub fn assert_contract(path: &str, method: &str, reply: &Reply) {
    let doc = super::contract();
    let op = &doc["paths"][path][method];
    let declared = super::resolve(&doc, &op["responses"][reply.status.as_str()]);
    let (media, entry) = declared["content"]
        .as_object()
        .and_then(|c| c.iter().next())
        .unwrap_or_else(|| panic!("{method} {path} declares no body for {}", reply.status));
    assert_eq!(reply.content_type.as_deref(), Some(media.as_str()));
    let mut errors = Vec::new();
    super::check(&doc, &entry["schema"], &reply.body, "$", &mut errors);
    assert!(errors.is_empty(), "{errors:?}");
}

pub fn assert_unauthenticated(reply: &Reply) {
    assert_eq!(reply.status, StatusCode::UNAUTHORIZED);
    assert_eq!(reply.body["code"], "unauthenticated");
    assert_contract("/me", "get", reply);
}

/// An in-memory `AccountStore` with the same observable rules as `PgAccountStore`.
#[derive(Default)]
pub struct MemoryAccounts {
    inner: Mutex<Memory>,
}

#[derive(Default)]
struct Memory {
    users: HashMap<String, User>,
    deleted: HashSet<[u8; 32]>,
    next: u128,
}

impl MemoryAccounts {
    pub fn mark_deleted(&self, marker: [u8; 32]) {
        self.inner.lock().unwrap().deleted.insert(marker);
    }

    pub fn rows(&self) -> usize {
        self.inner.lock().unwrap().users.len()
    }
}

impl AccountStore for MemoryAccounts {
    fn provision<'a>(
        &'a self,
        uid: &'a str,
        marker: &'a [u8; 32],
        profile: &'a ProviderProfile,
    ) -> AccountFuture<'a, User> {
        Box::pin(async move {
            let mut m = self.inner.lock().unwrap();
            if m.deleted.contains(marker) {
                return Err(AccountError::Deleted);
            }
            if !m.users.contains_key(uid) {
                m.next += 1;
                let user = User {
                    id: m.next.to_be_bytes(),
                    profile: profile.clone(),
                    language: "en".into(),
                    currency: "EUR".into(),
                    notifications_enabled: false,
                };
                m.users.insert(uid.to_owned(), user);
            }
            Ok(m.users[uid].clone())
        })
    }

    fn update_preferences<'a>(
        &'a self,
        user_id: [u8; 16],
        patch: &'a PreferencesPatch,
    ) -> AccountFuture<'a, User> {
        Box::pin(async move {
            let mut m = self.inner.lock().unwrap();
            let user = m
                .users
                .values_mut()
                .find(|u| u.id == user_id)
                .ok_or(AccountError::Deleted)?;
            if let Some(l) = &patch.language {
                user.language.clone_from(l);
            }
            if let Some(c) = &patch.currency {
                user.currency.clone_from(c);
            }
            if let Some(n) = patch.notifications_enabled {
                user.notifications_enabled = n;
            }
            Ok(user.clone())
        })
    }
}
