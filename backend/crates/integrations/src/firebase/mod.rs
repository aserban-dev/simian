//! Firebase ID-token verification (AD-5 step 1, FR-8, story 4-2): Google's signing keys
//! behind a [`KeySource`] and a [`FirebaseVerifier`] that checks `alg`, `kid`, the RS256
//! signature and then the claim rules of `simian_domain::account`. Keys are fetched only
//! through [`crate::http::OutboundClient`] (`System::FirebaseJwks`). Nothing here logs.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::signature::RsaPublicKeyComponents;
use serde_json::Value;
use simian_domain::account::{Claims, ProviderProfile, TokenError, validate_claims};
use simian_domain::systems::System;
use tokio::sync::Mutex;

use crate::http::{OutboundClient, OutboundRequest, Transport};

#[cfg(test)]
mod qa_tests;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
#[cfg(test)]
mod tests;

/// Google's signing keys as a JWK set (same keys and host as the X.509 endpoint).
pub const JWKS_URL: &str =
    "https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com";
/// Cache lifetime when the response has no usable `Cache-Control: max-age`.
pub const DEFAULT_MAX_AGE: Duration = Duration::from_secs(3600);
/// Least time between refetches triggered by an unknown `kid`.
pub const UNKNOWN_KID_REFETCH_SECS: i64 = 60;

/// One RSA public key as big-endian `n` and `e`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublicKey {
    pub n: Vec<u8>,
    pub e: Vec<u8>,
}

/// The keys of one fetch, by `kid`, and how long they may be cached.
#[derive(Debug, Clone, Default)]
pub struct KeySet {
    pub keys: HashMap<String, PublicKey>,
    pub max_age: Duration,
}

/// Why keys could not be fetched; carries no detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("signing keys unavailable")]
pub struct KeyFetchError;

pub type KeyFuture<'a> = Pin<Box<dyn Future<Output = Result<KeySet, KeyFetchError>> + Send + 'a>>;

/// Where signing keys come from; tests inject an in-memory source.
pub trait KeySource: Send + Sync {
    fn fetch(&self) -> KeyFuture<'_>;
}

/// Fetches the JWK set from Google through the shared outbound client.
pub struct GoogleKeySource<T: Transport + 'static> {
    client: Arc<OutboundClient<T>>,
}

impl<T: Transport + 'static> GoogleKeySource<T> {
    pub fn new(client: Arc<OutboundClient<T>>) -> Self {
        GoogleKeySource { client }
    }
}

impl<T: Transport + 'static> KeySource for GoogleKeySource<T> {
    fn fetch(&self) -> KeyFuture<'_> {
        Box::pin(async move {
            let resp = self
                .client
                .send(OutboundRequest::get(System::FirebaseJwks, JWKS_URL).idempotent())
                .await
                .map_err(|_| KeyFetchError)?;
            if resp.status != 200 {
                return Err(KeyFetchError);
            }
            let max_age = resp
                .headers
                .get_all("cache-control")
                .iter()
                .filter_map(|v| v.to_str().ok())
                .find_map(parse_max_age)
                .unwrap_or(DEFAULT_MAX_AGE);
            let keys = parse_jwks(&resp.body)?;
            Ok(KeySet { keys, max_age })
        })
    }
}

/// `max-age=N` out of a `Cache-Control` value.
pub fn parse_max_age(value: &str) -> Option<Duration> {
    value.split(',').find_map(|d| {
        let (k, v) = d.trim().split_once('=')?;
        if k.trim().eq_ignore_ascii_case("max-age") {
            v.trim()
                .trim_matches('"')
                .parse::<u64>()
                .ok()
                .map(Duration::from_secs)
        } else {
            None
        }
    })
}

/// Parses a JWK set; entries that are not usable RSA keys are skipped.
pub fn parse_jwks(body: &[u8]) -> Result<HashMap<String, PublicKey>, KeyFetchError> {
    let doc: Value = serde_json::from_slice(body).map_err(|_| KeyFetchError)?;
    let list = doc
        .get("keys")
        .and_then(Value::as_array)
        .ok_or(KeyFetchError)?;
    let mut keys = HashMap::new();
    for k in list {
        let field = |name: &str| k.get(name).and_then(Value::as_str);
        if field("kty") != Some("RSA") {
            continue;
        }
        let (Some(kid), Some(n), Some(e)) = (field("kid"), field("n"), field("e")) else {
            continue;
        };
        if let (Ok(n), Ok(e)) = (URL_SAFE_NO_PAD.decode(n), URL_SAFE_NO_PAD.decode(e)) {
            keys.insert(kid.to_owned(), PublicKey { n, e });
        }
    }
    Ok(keys)
}

/// A verified token: its claims and the provider profile it carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    pub claims: Claims,
    pub profile: ProviderProfile,
}

#[derive(Default)]
struct Cache {
    keys: HashMap<String, PublicKey>,
    /// Unix seconds at which the cached set stops being valid; `None` = never fetched.
    expires_at: Option<i64>,
    last_unknown_refetch: Option<i64>,
}

/// Verifies Firebase ID tokens for one project.
pub struct FirebaseVerifier {
    project_id: String,
    source: Arc<dyn KeySource>,
    cache: Mutex<Cache>,
}

impl FirebaseVerifier {
    pub fn new(project_id: impl Into<String>, source: Arc<dyn KeySource>) -> Self {
        FirebaseVerifier {
            project_id: project_id.into(),
            source,
            cache: Mutex::new(Cache::default()),
        }
    }

    /// Checks `token` at unix time `now`: header (`alg` RS256, `kid`), signature, then
    /// the claim rules. At most one key fetch per call.
    pub async fn verify(&self, token: &str, now: i64) -> Result<Verified, TokenError> {
        let mut parts = token.split('.');
        let (Some(h), Some(p), Some(s), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(TokenError::Malformed);
        };
        let decode = |part: &str| {
            URL_SAFE_NO_PAD
                .decode(part)
                .map_err(|_| TokenError::Malformed)
        };
        let header: Value =
            serde_json::from_slice(&decode(h)?).map_err(|_| TokenError::Malformed)?;
        if header.get("alg").and_then(Value::as_str) != Some("RS256") {
            return Err(TokenError::Malformed);
        }
        let kid = header
            .get("kid")
            .and_then(Value::as_str)
            .ok_or(TokenError::Malformed)?;
        let payload: Value =
            serde_json::from_slice(&decode(p)?).map_err(|_| TokenError::Malformed)?;
        let signature = decode(s)?;

        let key = self.key(kid, now).await?;
        let signed = &token.as_bytes()[..h.len() + 1 + p.len()];
        RsaPublicKeyComponents {
            n: &key.n,
            e: &key.e,
        }
        .verify(
            &ring::signature::RSA_PKCS1_2048_8192_SHA256,
            signed,
            &signature,
        )
        .map_err(|_| TokenError::BadSignature)?;

        let text = |name: &str| payload.get(name).and_then(Value::as_str);
        let int = |name: &str| payload.get(name).and_then(Value::as_i64);
        let (Some(iss), Some(aud), Some(sub), Some(exp), Some(iat)) = (
            text("iss"),
            text("aud"),
            text("sub"),
            int("exp"),
            int("iat"),
        ) else {
            return Err(TokenError::Malformed);
        };
        let claims = Claims {
            iss: iss.to_owned(),
            aud: aud.to_owned(),
            sub: sub.to_owned(),
            exp,
            iat,
        };
        validate_claims(&claims, &self.project_id, now)?;
        let profile = ProviderProfile {
            display_name: text("name").map(str::to_owned),
            email: text("email").map(str::to_owned),
            avatar_url: text("picture").map(str::to_owned),
        };
        Ok(Verified { claims, profile })
    }

    async fn key(&self, kid: &str, now: i64) -> Result<PublicKey, TokenError> {
        let mut cache = self.cache.lock().await;
        let mut fetched = false;
        if cache.expires_at.is_none_or(|t| now >= t) {
            // A failed fetch keeps any stale keys and backs off (see `refresh`).
            if self.refresh(&mut cache, now).await.is_err() && cache.keys.is_empty() {
                return Err(TokenError::KeysUnavailable);
            }
            fetched = true;
        }
        if let Some(k) = cache.keys.get(kid) {
            return Ok(k.clone());
        }
        let throttled = cache
            .last_unknown_refetch
            .is_some_and(|t| now >= t && now - t < UNKNOWN_KID_REFETCH_SECS);
        if fetched || throttled {
            return Err(TokenError::UnknownKey);
        }
        cache.last_unknown_refetch = Some(now);
        self.refresh(&mut cache, now).await?;
        cache.keys.get(kid).cloned().ok_or(TokenError::UnknownKey)
    }

    async fn refresh(&self, cache: &mut Cache, now: i64) -> Result<(), TokenError> {
        let set = match self.source.fetch().await {
            Ok(set) if !set.keys.is_empty() => set,
            _ => {
                // Bounded upstream calls: retry no sooner than the refetch floor, and
                // never replace good keys with an empty or failed set. A failed
                // unknown-kid refetch leaves an unexpired cache lifetime alone.
                if cache.expires_at.is_none_or(|t| now >= t) {
                    cache.expires_at = Some(now.saturating_add(UNKNOWN_KID_REFETCH_SECS));
                }
                return Err(TokenError::KeysUnavailable);
            }
        };
        let age = i64::try_from(set.max_age.as_secs())
            .unwrap_or(i64::MAX)
            .max(UNKNOWN_KID_REFETCH_SECS);
        cache.keys = set.keys;
        cache.expires_at = Some(now.saturating_add(age));
        Ok(())
    }
}
