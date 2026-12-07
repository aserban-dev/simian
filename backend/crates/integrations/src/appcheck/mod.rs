//! Firebase App Check token verification (AD-13, ADR 0038, FR-54.AC-2, story 4-3): the
//! App Check signing keys behind a [`KeySource`] and an [`AppCheckVerifier`] that checks
//! `alg`, `kid`, the RS256 signature, then `iss`, `aud`, `sub` and `exp`. Keys are
//! fetched only through [`crate::http::OutboundClient`] (`System::AppcheckJwks`) and
//! cached with the Firebase key cache. Nothing here logs.

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use simian_domain::systems::System;

use crate::firebase::{
    KeyCache, KeyError, KeyFuture, KeySource, Rs256Token, fetch_jwks, split_rs256, verify_rs256,
};
use crate::http::{OutboundClient, Transport};

#[cfg(test)]
mod tests;

/// The App Check public JWK set.
pub const JWKS_URL: &str = "https://firebaseappcheck.googleapis.com/v1/jwks";
/// Longest time the keys are cached, whatever `Cache-Control` says (register row
/// `appcheck_jwks`).
pub const MAX_KEY_AGE: Duration = Duration::from_secs(6 * 3600);
/// Issuer prefix; the project number follows.
pub const ISSUER_PREFIX: &str = "https://firebaseappcheck.googleapis.com/";

/// Fetches the App Check JWK set through the shared outbound client.
pub struct AppCheckKeySource<T: Transport + 'static> {
    client: Arc<OutboundClient<T>>,
}

impl<T: Transport + 'static> AppCheckKeySource<T> {
    pub fn new(client: Arc<OutboundClient<T>>) -> Self {
        AppCheckKeySource { client }
    }
}

impl<T: Transport + 'static> KeySource for AppCheckKeySource<T> {
    fn fetch(&self) -> KeyFuture<'_> {
        fetch_jwks(&self.client, System::AppcheckJwks, JWKS_URL)
    }
}

/// Why an App Check token was refused; `code()` is the stable `error_code` log value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AppCheckError {
    #[error("app check token missing")]
    Missing,
    #[error("app check token malformed")]
    Malformed,
    #[error("unknown app check signing key")]
    UnknownKey,
    #[error("bad app check signature")]
    BadSignature,
    #[error("bad app check issuer")]
    BadIssuer,
    #[error("bad app check audience")]
    BadAudience,
    #[error("app check subject not allowed")]
    BadSubject,
    #[error("app check token expired")]
    Expired,
    #[error("app check signing keys unavailable")]
    KeysUnavailable,
}

impl AppCheckError {
    pub fn code(self) -> &'static str {
        match self {
            AppCheckError::Missing => "appcheck_missing",
            AppCheckError::Malformed => "appcheck_malformed",
            AppCheckError::UnknownKey => "appcheck_unknown_key",
            AppCheckError::BadSignature => "appcheck_bad_signature",
            AppCheckError::BadIssuer => "appcheck_bad_issuer",
            AppCheckError::BadAudience => "appcheck_bad_audience",
            AppCheckError::BadSubject => "appcheck_bad_subject",
            AppCheckError::Expired => "appcheck_expired",
            AppCheckError::KeysUnavailable => "appcheck_keys_unavailable",
        }
    }
}

/// Verifies App Check tokens for one Firebase project and a list of app ids.
pub struct AppCheckVerifier {
    issuer: String,
    audience: String,
    app_ids: Vec<String>,
    keys: KeyCache,
}

impl AppCheckVerifier {
    pub fn new(
        project_number: impl AsRef<str>,
        app_ids: Vec<String>,
        source: Arc<dyn KeySource>,
    ) -> Self {
        let number = project_number.as_ref();
        AppCheckVerifier {
            issuer: format!("{ISSUER_PREFIX}{number}"),
            audience: format!("projects/{number}"),
            app_ids,
            keys: KeyCache::new(source, Some(MAX_KEY_AGE)),
        }
    }

    /// Checks `token` at unix time `now`: header (`alg` RS256, `kid`), signature, then
    /// `iss`, `aud` (an array holding `projects/<number>`), `sub` (an allowed app id) and
    /// an integer `exp` after `now`. At most one key fetch per call.
    pub async fn verify(&self, token: &str, now: i64) -> Result<(), AppCheckError> {
        let Rs256Token {
            kid,
            payload,
            signed,
            signature,
        } = split_rs256(token).ok_or(AppCheckError::Malformed)?;
        let key = self.keys.key(&kid, now).await.map_err(|e| match e {
            KeyError::Unavailable => AppCheckError::KeysUnavailable,
            KeyError::UnknownKey => AppCheckError::UnknownKey,
        })?;
        if !verify_rs256(&key, signed, &signature) {
            return Err(AppCheckError::BadSignature);
        }
        if payload.get("iss").and_then(Value::as_str) != Some(self.issuer.as_str()) {
            return Err(AppCheckError::BadIssuer);
        }
        let audience_ok = payload
            .get("aud")
            .and_then(Value::as_array)
            .is_some_and(|aud| aud.iter().any(|a| a.as_str() == Some(&self.audience)));
        if !audience_ok {
            return Err(AppCheckError::BadAudience);
        }
        let sub = payload.get("sub").and_then(Value::as_str);
        if !sub.is_some_and(|s| self.app_ids.iter().any(|id| id == s)) {
            return Err(AppCheckError::BadSubject);
        }
        let exp = payload
            .get("exp")
            .and_then(Value::as_i64)
            .ok_or(AppCheckError::Malformed)?;
        if exp <= now {
            return Err(AppCheckError::Expired);
        }
        Ok(())
    }
}
