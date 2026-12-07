//! Identity rules (AD-5, ADR 0031, story 4-2): which Firebase ID-token claims are
//! accepted, the profile a user row holds (NFR-P1 only) and the storage port the
//! `AuthUser` extractor provisions through. No I/O here (AD-1).

use std::future::Future;
use std::pin::Pin;

/// Issuer prefix of a Firebase ID token; the project id follows it.
pub const ISSUER_PREFIX: &str = "https://securetoken.google.com/";
/// Longest Firebase UID (Firebase limits `sub` to 128 characters).
pub const MAX_UID_LEN: usize = 128;

/// The registered claims of a decoded ID token whose RS256 signature has
/// already been checked. Times are seconds since the Unix epoch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Claims {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
}

/// Why a token is refused. Every variant is answered 401 `unauthenticated`;
/// `code()` is only for the `error_code` log field and never carries the token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum TokenError {
    #[error("token missing")]
    Missing,
    #[error("token malformed")]
    Malformed,
    #[error("unknown signing key")]
    UnknownKey,
    #[error("bad signature")]
    BadSignature,
    #[error("bad issuer")]
    BadIssuer,
    #[error("bad audience")]
    BadAudience,
    #[error("bad subject")]
    BadSubject,
    #[error("token expired")]
    Expired,
    #[error("token issued in the future")]
    IssuedInFuture,
    #[error("account deleted")]
    Deleted,
    #[error("signing keys unavailable")]
    KeysUnavailable,
}

impl TokenError {
    pub fn code(self) -> &'static str {
        match self {
            TokenError::Missing => "token_missing",
            TokenError::Malformed => "token_malformed",
            TokenError::UnknownKey => "token_unknown_key",
            TokenError::BadSignature => "token_bad_signature",
            TokenError::BadIssuer => "token_bad_issuer",
            TokenError::BadAudience => "token_bad_audience",
            TokenError::BadSubject => "token_bad_subject",
            TokenError::Expired => "token_expired",
            TokenError::IssuedInFuture => "token_issued_in_future",
            TokenError::Deleted => "account_deleted",
            TokenError::KeysUnavailable => "token_keys_unavailable",
        }
    }
}

/// Checks the AD-5 step-1 claim rules for `project_id` at time `now`
/// (FR-8.AC-1, FR-8.AC-2): `iss`, `aud`, a non-empty `sub` of at most
/// [`MAX_UID_LEN`] characters, `exp` after `now` and `iat` not after `now`.
/// No clock leeway is allowed. Returns the UID.
pub fn validate_claims<'c>(
    claims: &'c Claims,
    project_id: &str,
    now: i64,
) -> Result<&'c str, TokenError> {
    match claims.iss.strip_prefix(ISSUER_PREFIX) {
        Some(p) if !project_id.is_empty() && p == project_id => {}
        _ => return Err(TokenError::BadIssuer),
    }
    if claims.aud != project_id {
        return Err(TokenError::BadAudience);
    }
    if claims.sub.is_empty() || claims.sub.chars().count() > MAX_UID_LEN {
        return Err(TokenError::BadSubject);
    }
    if claims.exp <= now {
        return Err(TokenError::Expired);
    }
    if claims.iat > now {
        return Err(TokenError::IssuedInFuture);
    }
    Ok(&claims.sub)
}

/// Profile values copied from the provider at first sign-in (NFR-P1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProviderProfile {
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub avatar_url: Option<String>,
}

/// A user row as handlers see it. `id` is the only key user-scoped queries use (NFR-S4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: [u8; 16],
    pub profile: ProviderProfile,
    pub language: String,
    pub currency: String,
    pub notifications_enabled: bool,
}

/// Preference changes from `PATCH /me`; `None` leaves the value alone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreferencesPatch {
    pub language: Option<String>,
    pub currency: Option<String>,
    pub notifications_enabled: Option<bool>,
}

impl PreferencesPatch {
    pub fn is_empty(&self) -> bool {
        self.language.is_none() && self.currency.is_none() && self.notifications_enabled.is_none()
    }
}

/// Why an account call failed; never carries a UID or token.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AccountError {
    /// A deletion marker matches the UID (FR-8.AC-2).
    #[error("account deleted")]
    Deleted,
    #[error("account store unavailable")]
    Unavailable,
}

pub type AccountFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, AccountError>> + Send + 'a>>;

/// Storage port the `AuthUser` extractor and the `/me` handlers use.
pub trait AccountStore: Send + Sync {
    /// AD-5 step 3: in one transaction holding `pg_advisory_xact_lock` on
    /// `marker`, return [`AccountError::Deleted`] if a deletion marker matches,
    /// otherwise insert the user `ON CONFLICT (firebase_uid) DO NOTHING` and load it.
    fn provision<'a>(
        &'a self,
        uid: &'a str,
        marker: &'a [u8; 32],
        profile: &'a ProviderProfile,
    ) -> AccountFuture<'a, User>;

    /// Applies `patch` to the row with `user_id` and returns it.
    fn update_preferences<'a>(
        &'a self,
        user_id: [u8; 16],
        patch: &'a PreferencesPatch,
    ) -> AccountFuture<'a, User>;
}

#[cfg(test)]
mod tests;
