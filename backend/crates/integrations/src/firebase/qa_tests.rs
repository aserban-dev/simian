//! Story 4-2 QA (AC-1, FR-8.AC-1, FR-8.AC-3): `GoogleKeySource` through the shared
//! `OutboundClient` with a fake transport, so the register, the pinned host and the
//! `Cache-Control` handling are exercised without network (T-5).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use simian_domain::flags::Flags;
use simian_domain::systems::{
    BlockReason, BoxFuture, StateError, System, SystemState, SystemStatus,
};

use super::testkit::TestKey;
use super::*;
use crate::http::register::Row;
use crate::http::{HeaderMap, HeaderValue, Response, TransportError};

const PROJECT: &str = "demo-project";
const NOW: i64 = 1_800_000_000;

#[derive(Default)]
pub(crate) struct ScriptedTransport {
    script: Mutex<VecDeque<Response>>,
    urls: Mutex<Vec<String>>,
}

impl ScriptedTransport {
    fn new(script: Vec<Response>) -> ScriptedTransport {
        ScriptedTransport {
            script: Mutex::new(script.into()),
            urls: Mutex::default(),
        }
    }
    pub(crate) fn urls(&self) -> Vec<String> {
        self.urls.lock().unwrap().clone()
    }
}

impl Transport for ScriptedTransport {
    async fn send(&self, req: &OutboundRequest) -> Result<Response, TransportError> {
        self.urls.lock().unwrap().push(req.url.clone());
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .ok_or(TransportError::Other)
    }
}

/// A system state with no holds or blocks.
pub(crate) struct OpenState;

impl SystemState for OpenState {
    fn status(&self, _: System) -> BoxFuture<'_, Result<SystemStatus, StateError>> {
        Box::pin(async {
            Ok(SystemStatus {
                blocked: None,
                hold_remaining: None,
            })
        })
    }
    fn hold(&self, _: System, w: Duration, _: bool) -> BoxFuture<'_, Result<Duration, StateError>> {
        Box::pin(async move { Ok(w) })
    }
    fn record_throttle_event(&self, _: System) -> BoxFuture<'_, Result<u32, StateError>> {
        Box::pin(async { Ok(1) })
    }
    fn block(&self, _: System, _: BlockReason) -> BoxFuture<'_, Result<(), StateError>> {
        Box::pin(async { Ok(()) })
    }
}

fn jwks_row(status: &str) -> Vec<Row> {
    vec![Row {
        system: "firebase_jwks".into(),
        domain: "googleapis.com".into(),
        status: status.into(),
    }]
}

pub(crate) fn client(
    rows: Vec<Row>,
    script: Vec<Response>,
) -> Arc<OutboundClient<ScriptedTransport>> {
    Arc::new(OutboundClient::with_parts(
        rows,
        ScriptedTransport::new(script),
        Arc::new(Flags::default()),
        Arc::new(OpenState),
        Arc::new(|| 0.0),
        Arc::new(|| SystemTime::UNIX_EPOCH + Duration::from_secs(NOW as u64)),
    ))
}

fn key() -> &'static TestKey {
    static K: std::sync::OnceLock<TestKey> = std::sync::OnceLock::new();
    K.get_or_init(TestKey::generate)
}

pub(crate) fn jwk(kid: &str, k: &TestKey) -> Value {
    let p = k.public();
    json!({
        "kty": "RSA",
        "alg": "RS256",
        "use": "sig",
        "kid": kid,
        "n": URL_SAFE_NO_PAD.encode(&p.n),
        "e": URL_SAFE_NO_PAD.encode(&p.e),
    })
}

pub(crate) fn response(status: u16, cache_control: Option<&str>, body: Value) -> Response {
    let mut headers = HeaderMap::new();
    if let Some(cc) = cache_control {
        headers.insert("cache-control", HeaderValue::from_str(cc).unwrap());
    }
    Response {
        status,
        headers,
        body: body.to_string().into_bytes(),
    }
}

fn token(kid: &str) -> String {
    key().sign(
        &json!({"alg": "RS256", "kid": kid, "typ": "JWT"}),
        &json!({
            "iss": format!("https://securetoken.google.com/{PROJECT}"),
            "aud": PROJECT,
            "sub": "uid-1",
            "iat": NOW - 10,
            "exp": NOW + 3000,
        }),
    )
}

#[tokio::test]
async fn story_4_2_ac1_google_source_fetches_jwks_url_and_honours_max_age() {
    let c = client(
        jwks_row("Approved 2026-12-06"),
        vec![response(
            200,
            Some("public, max-age=21600, must-revalidate, no-transform"),
            json!({"keys": [jwk("kid-a", key()), {"kty": "EC", "kid": "ec"}]}),
        )],
    );
    let set = GoogleKeySource::new(c.clone()).fetch().await.unwrap();
    assert_eq!(set.max_age, Duration::from_secs(21600));
    assert_eq!(set.keys.len(), 1);
    assert_eq!(set.keys["kid-a"], key().public());
    assert_eq!(c.transport().urls(), vec![JWKS_URL.to_owned()]);
}

#[tokio::test]
async fn story_4_2_ac1_google_source_without_max_age_uses_default() {
    let c = client(
        jwks_row("Approved"),
        vec![response(200, None, json!({"keys": [jwk("kid-a", key())]}))],
    );
    let set = GoogleKeySource::new(c).fetch().await.unwrap();
    assert_eq!(set.max_age, DEFAULT_MAX_AGE);
}

#[tokio::test]
async fn story_4_2_ac1_google_source_non_200_or_bad_body_is_a_fetch_error() {
    for r in [
        response(404, None, json!({})),
        response(200, None, json!({"no_keys": []})),
        Response {
            status: 200,
            headers: HeaderMap::new(),
            body: b"not json".to_vec(),
        },
    ] {
        let c = client(jwks_row("Approved"), vec![r]);
        assert_eq!(
            GoogleKeySource::new(c).fetch().await.unwrap_err(),
            KeyFetchError
        );
    }
}

#[tokio::test]
async fn story_4_2_ac1_google_source_refuses_unapproved_register_row_before_io() {
    let c = client(
        jwks_row("Proposed"),
        vec![response(200, None, json!({"keys": [jwk("kid-a", key())]}))],
    );
    assert!(GoogleKeySource::new(c.clone()).fetch().await.is_err());
    assert!(c.transport().urls().is_empty(), "no request may leave");
}

#[tokio::test]
async fn story_4_2_ac1_verifier_over_google_source_caches_keys_until_max_age() {
    let body = json!({"keys": [jwk("kid-a", key())]});
    let c = client(
        jwks_row("Approved"),
        vec![
            response(200, Some("max-age=600"), body.clone()),
            response(200, Some("max-age=600"), body),
        ],
    );
    let v = FirebaseVerifier::new(PROJECT, Arc::new(GoogleKeySource::new(c.clone())));
    let t = token("kid-a");
    assert_eq!(v.verify(&t, NOW).await.unwrap().claims.sub, "uid-1");
    assert_eq!(v.verify(&t, NOW + 599).await.unwrap().claims.sub, "uid-1");
    assert_eq!(c.transport().urls().len(), 1, "cached within max-age");
    v.verify(&t, NOW + 600).await.unwrap();
    assert_eq!(
        c.transport().urls().len(),
        2,
        "refetched once max-age passed"
    );
}

#[tokio::test]
async fn story_4_2_ac1_rotation_through_google_source_causes_no_401() {
    let other = TestKey::generate();
    let c = client(
        jwks_row("Approved"),
        vec![
            response(
                200,
                Some("max-age=21600"),
                json!({"keys": [jwk("old", &other)]}),
            ),
            response(
                200,
                Some("max-age=21600"),
                json!({"keys": [jwk("old", &other), jwk("kid-a", key())]}),
            ),
        ],
    );
    let v = FirebaseVerifier::new(PROJECT, Arc::new(GoogleKeySource::new(c.clone())));
    // A token under the old key warms the cache; Google then rotates in `kid-a`
    // well before max-age, and its first token triggers exactly one refetch.
    let old = other.sign(
        &json!({"alg": "RS256", "kid": "old"}),
        &json!({
            "iss": format!("https://securetoken.google.com/{PROJECT}"),
            "aud": PROJECT,
            "sub": "uid-0",
            "iat": NOW - 10,
            "exp": NOW + 3000,
        }),
    );
    v.verify(&old, NOW).await.unwrap();
    let ok = v.verify(&token("kid-a"), NOW + 5).await;
    assert!(ok.is_ok(), "{ok:?}");
    assert_eq!(c.transport().urls().len(), 2);
}
