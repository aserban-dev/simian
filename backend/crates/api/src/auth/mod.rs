//! The `AuthUser` extractor (AD-5, FR-8, story 4-2): Bearer Firebase ID token, RS256
//! check against cached Google keys, claim rules, deletion-marker check and single-row
//! provisioning. Any failure is a 401 `unauthenticated` problem with no row written;
//! logs carry only a stable `error_code`, never the token, UID, marker or email.

pub mod me;

use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::response::{IntoResponse, Response};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;
use simian_domain::account::{AccountError, AccountStore, TokenError, User};
use simian_integrations::firebase::FirebaseVerifier;
use tracing::warn;
use uuid::Uuid;

use crate::{AppState, problem};

/// Least decoded length of `SIMIAN_MARKER_KEY`.
pub const MIN_MARKER_KEY_LEN: usize = 32;

/// The secret that keys deletion markers. Never printed.
#[derive(Clone)]
pub struct MarkerKey(Hmac<Sha256>);

impl MarkerKey {
    /// Parses hex of at least [`MIN_MARKER_KEY_LEN`] decoded bytes.
    pub fn from_hex(text: &str) -> Option<MarkerKey> {
        let text = text.trim();
        if !text.len().is_multiple_of(2)
            || text.len() / 2 < MIN_MARKER_KEY_LEN
            || !text.bytes().all(|b| b.is_ascii_hexdigit())
        {
            return None;
        }
        let bytes = text
            .as_bytes()
            .chunks(2)
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).ok()?, 16).ok())
            .collect::<Option<Vec<u8>>>()?;
        // HMAC accepts any key length; the keyed state is built once here, at
        // startup, so the request path has no fallible step (C-B6).
        Hmac::<Sha256>::new_from_slice(&bytes).ok().map(MarkerKey)
    }

    /// `HMAC-SHA-256(marker_key, uid)` (AD-5).
    pub fn marker(&self, uid: &str) -> [u8; 32] {
        let mut mac = self.0.clone();
        mac.update(uid.as_bytes());
        let mut out = [0u8; 32];
        out.copy_from_slice(&mac.finalize().into_bytes());
        out
    }
}

impl fmt::Debug for MarkerKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MarkerKey(<redacted>)")
    }
}

/// Everything `AuthUser` needs. The default is unconfigured: every call is a 401 with
/// `error_code = auth_not_configured`.
#[derive(Clone)]
pub struct Auth {
    pub verifier: Option<Arc<FirebaseVerifier>>,
    pub marker_key: Option<Arc<MarkerKey>>,
    pub accounts: Option<Arc<dyn AccountStore>>,
    /// Unix seconds; injectable so tests need no wall clock (T-5).
    pub clock: Arc<dyn Fn() -> i64 + Send + Sync>,
}

pub fn system_clock() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

impl Default for Auth {
    fn default() -> Self {
        Auth {
            verifier: None,
            marker_key: None,
            accounts: None,
            clock: Arc::new(system_clock),
        }
    }
}

/// The signed-in caller; user-scoped queries use `user_id` only (NFR-S4).
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub user: User,
}

/// A refused request: 401 `unauthenticated`, or 503 when the user store is down.
#[derive(Debug)]
pub struct AuthRejection(StatusCode);

impl IntoResponse for AuthRejection {
    fn into_response(self) -> Response {
        if self.0 == StatusCode::UNAUTHORIZED {
            problem(StatusCode::UNAUTHORIZED, "unauthenticated", "Unauthorized")
        } else {
            problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "Service Unavailable",
            )
        }
    }
}

fn reject(code: &'static str) -> AuthRejection {
    warn!(event = "auth_rejected", error_code = code);
    AuthRejection(StatusCode::UNAUTHORIZED)
}

fn bearer(parts: &Parts) -> Option<&str> {
    let value = parts.headers.get(AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && !token.is_empty()).then_some(token)
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AuthRejection;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let auth = &state.auth;
        let (Some(verifier), Some(key), Some(accounts)) =
            (&auth.verifier, &auth.marker_key, &auth.accounts)
        else {
            return Err(reject("auth_not_configured"));
        };
        let token = bearer(parts).ok_or_else(|| reject(TokenError::Missing.code()))?;
        let verified = verifier
            .verify(token, (auth.clock)())
            .await
            .map_err(|e| reject(e.code()))?;
        let uid = &verified.claims.sub;
        let marker = key.marker(uid);
        match accounts.provision(uid, &marker, &verified.profile).await {
            Ok(user) => Ok(AuthUser {
                user_id: Uuid::from_bytes(user.id),
                user,
            }),
            Err(AccountError::Deleted) => Err(reject(TokenError::Deleted.code())),
            Err(AccountError::Unavailable) => {
                warn!(event = "auth_store_failed", error_code = "db_unavailable");
                Err(AuthRejection(StatusCode::SERVICE_UNAVAILABLE))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn story_4_2_marker_key_needs_32_hex_bytes_and_is_redacted() {
        assert!(MarkerKey::from_hex(&"ab".repeat(31)).is_none());
        assert!(MarkerKey::from_hex(&"zz".repeat(32)).is_none());
        assert!(MarkerKey::from_hex(&"a".repeat(65)).is_none());
        let key = MarkerKey::from_hex(&"ab".repeat(32)).unwrap();
        assert_eq!(format!("{key:?}"), "MarkerKey(<redacted>)");
        assert_eq!(key.marker("u"), key.marker("u"));
        assert_ne!(key.marker("u"), key.marker("v"));
        let other = MarkerKey::from_hex(&"cd".repeat(32)).unwrap();
        assert_ne!(key.marker("u"), other.marker("u"));
    }

    #[test]
    fn story_4_2_ac2_marker_is_rfc_4231_hmac_sha_256() {
        // RFC 4231 test case 6: a 131-byte key of 0xaa.
        let key = MarkerKey::from_hex(&"aa".repeat(131)).unwrap();
        let hex: String = key
            .marker("Test Using Larger Than Block-Size Key - Hash Key First")
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            hex,
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }
}
