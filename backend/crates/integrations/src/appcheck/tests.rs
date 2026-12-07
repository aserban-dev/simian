//! Story 4-3 (AC-1..AC-3, AD-13): App Check token rules, the capped key cache and the
//! JWKS source through `OutboundClient`, with keys and clock injected (T-2, T-3, T-5).

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::{Value, json};

use super::*;
use crate::firebase::KeySet;
use crate::firebase::qa_tests::{client, jwk, response};
use crate::firebase::testkit::{MemoryKeySource, TestKey};
use crate::http::register::Row;

const NUMBER: &str = "123456789012";
const APP: &str = "1:123456789012:android:abc123";
const NOW: i64 = 1_800_000_000;
const KID: &str = "ac-kid-1";

struct Keys {
    signer: TestKey,
    other: TestKey,
}

fn keys() -> &'static Keys {
    static K: OnceLock<Keys> = OnceLock::new();
    K.get_or_init(|| Keys {
        signer: TestKey::generate(),
        other: TestKey::generate(),
    })
}

fn set(entries: &[(&str, &TestKey)], max_age: u64) -> KeySet {
    let mut set = KeySet {
        max_age: Duration::from_secs(max_age),
        ..Default::default()
    };
    for (kid, key) in entries {
        set.keys.insert((*kid).to_owned(), key.public());
    }
    set
}

fn source() -> Arc<MemoryKeySource> {
    Arc::new(MemoryKeySource::new(set(&[(KID, &keys().signer)], 3600)))
}

fn verifier(src: &Arc<MemoryKeySource>) -> AppCheckVerifier {
    AppCheckVerifier::new(
        NUMBER,
        vec!["1:123456789012:ios:def456".to_owned(), APP.to_owned()],
        src.clone(),
    )
}

fn claims() -> Value {
    json!({
        "iss": format!("https://firebaseappcheck.googleapis.com/{NUMBER}"),
        "aud": [format!("projects/{NUMBER}"), "projects/my-project-id"],
        "sub": APP,
        "iat": NOW - 10,
        "exp": NOW + 3600,
    })
}

fn header(kid: &str) -> Value {
    json!({"alg": "RS256", "kid": kid, "typ": "JWT"})
}

fn with(field: &str, value: Value) -> Value {
    let mut c = claims();
    c[field] = value;
    c
}

async fn check(token: &str) -> Result<(), AppCheckError> {
    verifier(&source()).verify(token, NOW).await
}

#[tokio::test]
async fn story_4_3_ac1_valid_token_is_accepted() {
    let token = keys().signer.sign(&header(KID), &claims());
    assert_eq!(check(&token).await, Ok(()));
}

#[tokio::test]
async fn story_4_3_ac2_bad_signature_unknown_kid_or_wrong_alg_is_refused() {
    let k = keys();
    let bad_sig = k.other.sign(&header(KID), &claims());
    assert_eq!(check(&bad_sig).await, Err(AppCheckError::BadSignature));
    let unknown = k.signer.sign(&header("nope"), &claims());
    assert_eq!(check(&unknown).await, Err(AppCheckError::UnknownKey));
    let hs = k
        .signer
        .sign(&json!({"alg": "HS256", "kid": KID}), &claims());
    assert_eq!(check(&hs).await, Err(AppCheckError::Malformed));
    let none = k
        .signer
        .sign(&json!({"alg": "none", "kid": KID}), &claims());
    assert_eq!(check(&none).await, Err(AppCheckError::Malformed));
    let no_kid = k.signer.sign(&json!({"alg": "RS256"}), &claims());
    assert_eq!(check(&no_kid).await, Err(AppCheckError::Malformed));
    for junk in ["", "a.b", "a.b.c.d", "!!.!!.!!"] {
        assert_eq!(check(junk).await, Err(AppCheckError::Malformed), "{junk}");
    }
}

#[tokio::test]
async fn story_4_3_ac2_claim_rules() {
    let k = &keys().signer;
    let cases = [
        (
            with("iss", json!("https://firebaseappcheck.googleapis.com/999")),
            AppCheckError::BadIssuer,
        ),
        (
            with(
                "iss",
                json!(format!("https://securetoken.google.com/{NUMBER}")),
            ),
            AppCheckError::BadIssuer,
        ),
        (
            with("aud", json!(format!("projects/{NUMBER}"))),
            AppCheckError::BadAudience,
        ),
        (
            with("aud", json!(["projects/999"])),
            AppCheckError::BadAudience,
        ),
        (with("aud", json!([])), AppCheckError::BadAudience),
        (
            with("sub", json!("1:123456789012:android:other")),
            AppCheckError::BadSubject,
        ),
        (with("sub", json!(42)), AppCheckError::BadSubject),
        (with("exp", json!(NOW)), AppCheckError::Expired),
        (with("exp", json!(NOW - 1)), AppCheckError::Expired),
        (with("exp", json!("later")), AppCheckError::Malformed),
        (with("exp", json!(1.8e9 + 3600.5)), AppCheckError::Malformed),
    ];
    for (claims, expected) in cases {
        let token = k.sign(&header(KID), &claims);
        assert_eq!(check(&token).await, Err(expected), "{claims}");
    }
    let mut no_iss = claims();
    no_iss.as_object_mut().unwrap().remove("iss");
    let token = k.sign(&header(KID), &no_iss);
    assert_eq!(check(&token).await, Err(AppCheckError::BadIssuer));
}

#[tokio::test]
async fn story_4_3_ac2_unconfigured_app_list_refuses_every_subject() {
    let src = source();
    let v = AppCheckVerifier::new(NUMBER, Vec::new(), src);
    let token = keys().signer.sign(&header(KID), &claims());
    assert_eq!(v.verify(&token, NOW).await, Err(AppCheckError::BadSubject));
}

#[tokio::test]
async fn story_4_3_ac3_unknown_kid_refetches_once_per_minute() {
    let src = source();
    let v = verifier(&src);
    let k = keys();
    let good = k.signer.sign(&header(KID), &claims());
    assert_eq!(v.verify(&good, NOW).await, Ok(()));
    assert_eq!(src.fetches(), 1);
    // Rotation: a new kid triggers one refetch and is accepted.
    src.set(set(&[(KID, &k.signer), ("ac-kid-2", &k.other)], 3600));
    let rotated = k.other.sign(&header("ac-kid-2"), &claims());
    assert_eq!(v.verify(&rotated, NOW + 1).await, Ok(()));
    assert_eq!(src.fetches(), 2);
    // Another unknown kid within 60 s of that refetch does not fetch again.
    let unknown = k.signer.sign(&header("ac-kid-3"), &claims());
    assert_eq!(
        v.verify(&unknown, NOW + 2).await,
        Err(AppCheckError::UnknownKey)
    );
    assert_eq!(src.fetches(), 2);
    assert_eq!(
        v.verify(&unknown, NOW + 61).await,
        Err(AppCheckError::UnknownKey)
    );
    assert_eq!(src.fetches(), 3);
}

#[tokio::test]
async fn story_4_3_ac3_key_cache_is_capped_at_six_hours() {
    let src = Arc::new(MemoryKeySource::new(set(&[(KID, &keys().signer)], 86_400)));
    let v = verifier(&src);
    let token = |now: i64| {
        keys()
            .signer
            .sign(&header(KID), &with("exp", json!(now + 3600)))
    };
    assert_eq!(v.verify(&token(NOW), NOW).await, Ok(()));
    let cap = i64::try_from(MAX_KEY_AGE.as_secs()).unwrap();
    assert_eq!(cap, 21_600);
    let before = NOW + cap - 1;
    assert_eq!(v.verify(&token(before), before).await, Ok(()));
    assert_eq!(src.fetches(), 1, "cached within the cap");
    let after = NOW + cap;
    assert_eq!(v.verify(&token(after), after).await, Ok(()));
    assert_eq!(
        src.fetches(),
        2,
        "refetched at the 6 h cap despite max-age=86400"
    );
}

#[tokio::test]
async fn story_4_3_ac3_short_max_age_has_a_sixty_second_floor() {
    let src = Arc::new(MemoryKeySource::new(set(&[(KID, &keys().signer)], 5)));
    let v = verifier(&src);
    let token = keys().signer.sign(&header(KID), &claims());
    assert_eq!(v.verify(&token, NOW).await, Ok(()));
    assert_eq!(v.verify(&token, NOW + 59).await, Ok(()));
    assert_eq!(src.fetches(), 1);
    assert_eq!(v.verify(&token, NOW + 60).await, Ok(()));
    assert_eq!(src.fetches(), 2);
}

#[tokio::test]
async fn story_4_3_ac2_unknown_kid_with_failed_refetch_is_unknown_key() {
    let src = source();
    let v = verifier(&src);
    let good = keys().signer.sign(&header(KID), &claims());
    assert_eq!(v.verify(&good, NOW).await, Ok(()));
    src.set_failing(true);
    // A made-up kid while cached keys are fresh is a token failure, not an outage.
    let forged = keys().signer.sign(&header("made-up-kid"), &claims());
    assert_eq!(
        v.verify(&forged, NOW + 1).await,
        Err(AppCheckError::UnknownKey)
    );
    assert_eq!(src.fetches(), 2);
    assert_eq!(v.verify(&good, NOW + 2).await, Ok(()));
}

#[tokio::test]
async fn story_4_3_ac2_keys_unavailable_is_refused() {
    let src = source();
    src.set_failing(true);
    let token = keys().signer.sign(&header(KID), &claims());
    assert_eq!(
        verifier(&src).verify(&token, NOW).await,
        Err(AppCheckError::KeysUnavailable)
    );
}

fn appcheck_row(status: &str) -> Vec<Row> {
    vec![Row {
        system: "appcheck_jwks".into(),
        domain: "firebaseappcheck.googleapis.com".into(),
        status: status.into(),
    }]
}

#[tokio::test]
async fn story_4_3_ac3_source_fetches_the_appcheck_jwks_through_outbound_client() {
    let c = client(
        appcheck_row("Approved 2026-12-06"),
        vec![response(
            200,
            Some("public, max-age=21600"),
            json!({"keys": [jwk(KID, &keys().signer)]}),
        )],
    );
    let set = AppCheckKeySource::new(c.clone()).fetch().await.unwrap();
    assert_eq!(set.max_age, Duration::from_secs(21_600));
    assert_eq!(set.keys[KID], keys().signer.public());
    assert_eq!(c.transport().urls(), vec![JWKS_URL.to_owned()]);
    assert_eq!(JWKS_URL, "https://firebaseappcheck.googleapis.com/v1/jwks");
}

#[tokio::test]
async fn story_4_3_ac3_source_refuses_unapproved_row_before_io() {
    let c = client(appcheck_row("Proposed"), Vec::new());
    assert!(AppCheckKeySource::new(c.clone()).fetch().await.is_err());
    assert!(c.transport().urls().is_empty());
}

#[test]
fn story_4_3_error_codes_are_stable_and_distinct() {
    let all = [
        AppCheckError::Missing,
        AppCheckError::Malformed,
        AppCheckError::UnknownKey,
        AppCheckError::BadSignature,
        AppCheckError::BadIssuer,
        AppCheckError::BadAudience,
        AppCheckError::BadSubject,
        AppCheckError::Expired,
        AppCheckError::KeysUnavailable,
    ];
    let codes: std::collections::BTreeSet<_> = all.iter().map(|e| e.code()).collect();
    assert_eq!(codes.len(), all.len());
    assert!(codes.iter().all(|c| c.starts_with("appcheck_")));
}

// QA (Eufrosina): exact-match and per-environment claim rules (AC-1, AD-13).

#[tokio::test]
async fn story_4_3_ac1_every_listed_app_and_a_single_audience_are_accepted() {
    let k = &keys().signer;
    let ios = with("sub", json!("1:123456789012:ios:def456"));
    assert_eq!(check(&k.sign(&header(KID), &ios)).await, Ok(()));
    let single = with("aud", json!([format!("projects/{NUMBER}")]));
    assert_eq!(check(&k.sign(&header(KID), &single)).await, Ok(()));
    let reordered = with(
        "aud",
        json!(["projects/my-project-id", format!("projects/{NUMBER}")]),
    );
    assert_eq!(check(&k.sign(&header(KID), &reordered)).await, Ok(()));
}

#[tokio::test]
async fn story_4_3_ac1_claims_match_exactly_not_by_prefix_or_case() {
    let k = &keys().signer;
    let cases = [
        (
            with(
                "iss",
                json!(format!("https://firebaseappcheck.googleapis.com/{NUMBER}/")),
            ),
            AppCheckError::BadIssuer,
        ),
        (
            with(
                "iss",
                json!(format!("http://firebaseappcheck.googleapis.com/{NUMBER}")),
            ),
            AppCheckError::BadIssuer,
        ),
        (
            with(
                "iss",
                json!(format!("https://FirebaseAppCheck.googleapis.com/{NUMBER}")),
            ),
            AppCheckError::BadIssuer,
        ),
        (
            with("iss", json!([format!("{ISSUER_PREFIX}{NUMBER}")])),
            AppCheckError::BadIssuer,
        ),
        (
            with("aud", json!([format!("projects/{NUMBER}0")])),
            AppCheckError::BadAudience,
        ),
        (
            with("aud", json!([format!("Projects/{NUMBER}")])),
            AppCheckError::BadAudience,
        ),
        (with("aud", json!([NUMBER])), AppCheckError::BadAudience),
        (
            with("sub", json!(format!("{APP}x"))),
            AppCheckError::BadSubject,
        ),
        (
            with("sub", json!("1:123456789012:android:abc")),
            AppCheckError::BadSubject,
        ),
        (with("sub", json!("")), AppCheckError::BadSubject),
        (with("sub", json!([APP])), AppCheckError::BadSubject),
    ];
    for (claims, expected) in cases {
        let token = k.sign(&header(KID), &claims);
        assert_eq!(check(&token).await, Err(expected), "{claims}");
    }
}

#[tokio::test]
async fn story_4_3_ac1_token_of_another_environment_is_refused() {
    // Same signing keys (Google's), different project number and app list per env.
    const PROD: &str = "999999999999";
    const PROD_APP: &str = "1:999999999999:android:prod01";
    let src = source();
    let prod = AppCheckVerifier::new(PROD, vec![PROD_APP.to_owned()], src.clone());
    let dev_token = keys().signer.sign(&header(KID), &claims());
    assert_eq!(
        prod.verify(&dev_token, NOW).await,
        Err(AppCheckError::BadIssuer)
    );
    let prod_claims = json!({
        "iss": format!("{ISSUER_PREFIX}{PROD}"),
        "aud": [format!("projects/{PROD}")],
        "sub": PROD_APP,
        "exp": NOW + 3600,
    });
    let prod_token = keys().signer.sign(&header(KID), &prod_claims);
    assert_eq!(prod.verify(&prod_token, NOW).await, Ok(()));
    assert_eq!(
        verifier(&src).verify(&prod_token, NOW).await,
        Err(AppCheckError::BadIssuer)
    );
    // Right project but an app listed only in the other environment.
    let mut cross = claims();
    cross["sub"] = json!(PROD_APP);
    let cross = keys().signer.sign(&header(KID), &cross);
    assert_eq!(
        verifier(&src).verify(&cross, NOW).await,
        Err(AppCheckError::BadSubject)
    );
}
