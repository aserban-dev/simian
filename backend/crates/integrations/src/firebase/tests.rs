use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::{Value, json};
use simian_domain::account::TokenError;

use super::testkit::{MemoryKeySource, TestKey};
use super::*;

const PROJECT: &str = "demo-project";
const NOW: i64 = 1_800_000_000;

struct Keys {
    a: TestKey,
    b: TestKey,
}

fn keys() -> &'static Keys {
    static K: OnceLock<Keys> = OnceLock::new();
    K.get_or_init(|| Keys {
        a: TestKey::generate(),
        b: TestKey::generate(),
    })
}

fn set(entries: &[(&str, &TestKey)], max_age: u64) -> KeySet {
    KeySet {
        keys: entries
            .iter()
            .map(|(kid, k)| ((*kid).to_owned(), k.public()))
            .collect::<HashMap<_, _>>(),
        max_age: Duration::from_secs(max_age),
    }
}

fn claims() -> Value {
    json!({
        "iss": format!("https://securetoken.google.com/{PROJECT}"),
        "aud": PROJECT,
        "sub": "uid-1",
        "iat": NOW - 10,
        "exp": NOW + 3000,
        "name": "Ada",
        "email": "ada@example.test",
        "picture": "https://img.example.test/a.png",
    })
}

fn header(kid: &str) -> Value {
    json!({"alg": "RS256", "kid": kid, "typ": "JWT"})
}

fn verifier(src: &Arc<MemoryKeySource>) -> FirebaseVerifier {
    FirebaseVerifier::new(PROJECT, src.clone())
}

#[tokio::test]
async fn story_4_2_ac1_valid_token_returns_claims_and_profile() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 3600)));
    let v = verifier(&src)
        .verify(&keys().a.sign(&header("k1"), &claims()), NOW)
        .await
        .unwrap();
    assert_eq!(v.claims.sub, "uid-1");
    assert_eq!(v.profile.display_name.as_deref(), Some("Ada"));
    assert_eq!(v.profile.email.as_deref(), Some("ada@example.test"));
}

#[tokio::test]
async fn story_4_2_ac1_bad_signature_is_refused() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 3600)));
    let token = keys().b.sign(&header("k1"), &claims());
    assert_eq!(
        verifier(&src).verify(&token, NOW).await.unwrap_err(),
        TokenError::BadSignature
    );
}

#[tokio::test]
async fn story_4_2_ac1_wrong_alg_or_missing_kid_is_refused() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 3600)));
    let v = verifier(&src);
    let hs = keys()
        .a
        .sign(&json!({"alg": "HS256", "kid": "k1"}), &claims());
    assert_eq!(v.verify(&hs, NOW).await.unwrap_err(), TokenError::Malformed);
    let none = keys().a.sign(&json!({"alg": "RS256"}), &claims());
    assert_eq!(
        v.verify(&none, NOW).await.unwrap_err(),
        TokenError::Malformed
    );
    assert_eq!(
        v.verify("a.b", NOW).await.unwrap_err(),
        TokenError::Malformed
    );
    assert_eq!(
        v.verify("a.b.c.d", NOW).await.unwrap_err(),
        TokenError::Malformed
    );
}

#[tokio::test]
async fn story_4_2_ac3_unknown_kid_refetches_once_then_accepts_rotated_key() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 3600)));
    let v = verifier(&src);
    v.verify(&keys().a.sign(&header("k1"), &claims()), NOW)
        .await
        .unwrap();
    assert_eq!(src.fetches(), 1);
    src.set(set(&[("k1", &keys().a), ("k2", &keys().b)], 3600));
    v.verify(&keys().b.sign(&header("k2"), &claims()), NOW)
        .await
        .unwrap();
    assert_eq!(src.fetches(), 2);
}

#[tokio::test]
async fn story_4_2_ac3_unknown_kid_after_refetch_is_refused_and_throttled() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 3600)));
    let v = verifier(&src);
    let token = keys().a.sign(&header("nope"), &claims());
    // First call: cold cache fetches once and does not fetch again.
    assert_eq!(
        v.verify(&token, NOW).await.unwrap_err(),
        TokenError::UnknownKey
    );
    assert_eq!(src.fetches(), 1);
    // Second: one unknown-kid refetch.
    assert_eq!(
        v.verify(&token, NOW).await.unwrap_err(),
        TokenError::UnknownKey
    );
    assert_eq!(src.fetches(), 2);
    // Within 60 s: no further upstream call.
    assert_eq!(
        v.verify(&token, NOW + 30).await.unwrap_err(),
        TokenError::UnknownKey
    );
    assert_eq!(src.fetches(), 2);
    // After 60 s: one more.
    assert_eq!(
        v.verify(&token, NOW + 61).await.unwrap_err(),
        TokenError::UnknownKey
    );
    assert_eq!(src.fetches(), 3);
}

#[tokio::test]
async fn story_4_2_ac3_cache_is_kept_until_max_age_then_refetched() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 100)));
    let v = verifier(&src);
    let ok = |at: i64| {
        let mut c = claims();
        c["iat"] = json!(at - 10);
        c["exp"] = json!(at + 1000);
        keys().a.sign(&header("k1"), &c)
    };
    v.verify(&ok(NOW), NOW).await.unwrap();
    v.verify(&ok(NOW + 99), NOW + 99).await.unwrap();
    assert_eq!(src.fetches(), 1);
    v.verify(&ok(NOW + 100), NOW + 100).await.unwrap();
    assert_eq!(src.fetches(), 2);
}

#[tokio::test]
async fn story_4_2_ac1_fetch_failure_is_refused() {
    let src = Arc::new(MemoryKeySource::default());
    src.set_failing(true);
    let token = keys().a.sign(&header("k1"), &claims());
    assert_eq!(
        verifier(&src).verify(&token, NOW).await.unwrap_err(),
        TokenError::KeysUnavailable
    );
}

#[tokio::test]
async fn story_4_2_ac1_failed_refresh_keeps_stale_keys_and_backs_off() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 100)));
    let v = verifier(&src);
    let ok = |at: i64| {
        let mut c = claims();
        c["iat"] = json!(at - 10);
        c["exp"] = json!(at + 1000);
        keys().a.sign(&header("k1"), &c)
    };
    v.verify(&ok(NOW), NOW).await.unwrap();
    src.set_failing(true);
    // Expired cache, failing fetch: the stale key still verifies.
    v.verify(&ok(NOW + 100), NOW + 100).await.unwrap();
    assert_eq!(src.fetches(), 2);
    // No further fetch until the 60 s back-off has passed.
    v.verify(&ok(NOW + 159), NOW + 159).await.unwrap();
    assert_eq!(src.fetches(), 2);
    v.verify(&ok(NOW + 160), NOW + 160).await.unwrap();
    assert_eq!(src.fetches(), 3);
}

#[tokio::test]
async fn story_4_2_ac1_empty_key_set_does_not_replace_good_keys() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 100)));
    let v = verifier(&src);
    let ok = |at: i64| {
        let mut c = claims();
        c["iat"] = json!(at - 10);
        c["exp"] = json!(at + 1000);
        keys().a.sign(&header("k1"), &c)
    };
    v.verify(&ok(NOW), NOW).await.unwrap();
    src.set(set(&[], 100));
    v.verify(&ok(NOW + 100), NOW + 100).await.unwrap();
}

#[tokio::test]
async fn story_4_2_ac2_claim_rules_apply_after_signature() {
    let src = Arc::new(MemoryKeySource::new(set(&[("k1", &keys().a)], 3600)));
    let v = verifier(&src);
    let with = |f: &dyn Fn(&mut Value)| {
        let mut c = claims();
        f(&mut c);
        keys().a.sign(&header("k1"), &c)
    };
    let bad_iss = with(&|c| c["iss"] = json!("https://evil.example/x"));
    let bad_aud = with(&|c| c["aud"] = json!("other"));
    let no_sub = with(&|c| c["sub"] = json!(""));
    let expired = with(&|c| c["exp"] = json!(NOW));
    let future = with(&|c| c["iat"] = json!(NOW + 1));
    let missing = with(&|c| {
        c.as_object_mut().unwrap().remove("exp");
    });
    for (t, e) in [
        (bad_iss, TokenError::BadIssuer),
        (bad_aud, TokenError::BadAudience),
        (no_sub, TokenError::BadSubject),
        (expired, TokenError::Expired),
        (future, TokenError::IssuedInFuture),
        (missing, TokenError::Malformed),
    ] {
        assert_eq!(v.verify(&t, NOW).await.unwrap_err(), e);
    }
}

#[test]
fn story_4_2_ac3_max_age_and_jwks_parsing() {
    assert_eq!(
        parse_max_age("public, max-age=19845, must-revalidate"),
        Some(Duration::from_secs(19845))
    );
    assert_eq!(parse_max_age("no-store"), None);
    let body = br#"{"keys":[{"kty":"RSA","kid":"a","n":"AQAB","e":"AQAB"},{"kty":"EC","kid":"b"},{"kty":"RSA","kid":"c"}]}"#;
    let keys = parse_jwks(body).unwrap();
    assert_eq!(keys.len(), 1);
    assert_eq!(keys["a"].e, vec![1, 0, 1]);
    assert!(parse_jwks(b"{}").is_err());
}
