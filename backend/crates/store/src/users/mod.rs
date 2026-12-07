//! Owner of the `users` table and reader of `deletion_markers` (AD-5, NFR-P1, NFR-S4).
//! `provision` is the only place a user row is created; every other query is keyed by
//! the row's `id`. Every call has its own timeout (C-8).

use std::time::Duration;

use simian_domain::account::{
    AccountError, AccountFuture, AccountStore, PreferencesPatch, ProviderProfile, User,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::bounded;

/// PostgreSQL implementation of [`AccountStore`].
#[derive(Clone)]
pub struct PgAccountStore {
    pool: PgPool,
    timeout: Duration,
}

impl PgAccountStore {
    pub fn new(pool: PgPool, timeout: Duration) -> Self {
        PgAccountStore { pool, timeout }
    }
}

fn unavailable<E>(_: E) -> AccountError {
    AccountError::Unavailable
}

/// Advisory-lock key: the first 8 marker bytes, big endian.
fn lock_key(marker: &[u8; 32]) -> i64 {
    let mut head = [0u8; 8];
    head.copy_from_slice(&marker[..8]);
    i64::from_be_bytes(head)
}

#[allow(clippy::too_many_arguments)]
fn user(
    id: Uuid,
    display_name: Option<String>,
    email: Option<String>,
    avatar_url: Option<String>,
    language: String,
    currency: String,
    notifications_enabled: bool,
) -> User {
    User {
        id: id.into_bytes(),
        profile: ProviderProfile {
            display_name,
            email,
            avatar_url,
        },
        language,
        currency,
        notifications_enabled,
    }
}

impl AccountStore for PgAccountStore {
    fn provision<'a>(
        &'a self,
        uid: &'a str,
        marker: &'a [u8; 32],
        profile: &'a ProviderProfile,
    ) -> AccountFuture<'a, User> {
        Box::pin(async move {
            let t = self.timeout;
            let mut tx = bounded(t, self.pool.begin()).await.map_err(unavailable)?;
            bounded(
                t,
                sqlx::query!(
                    r#"SELECT 1 AS "locked!" FROM (SELECT pg_advisory_xact_lock($1)) AS l"#,
                    lock_key(marker)
                )
                .fetch_one(&mut *tx),
            )
            .await
            .map_err(unavailable)?;
            let deleted = bounded(
                t,
                sqlx::query_scalar!(
                    r#"SELECT EXISTS (SELECT 1 FROM deletion_markers WHERE marker = $1) AS "deleted!""#,
                    &marker[..]
                )
                .fetch_one(&mut *tx),
            )
            .await
            .map_err(unavailable)?;
            if deleted {
                return Err(AccountError::Deleted);
            }
            bounded(
                t,
                sqlx::query!(
                    "INSERT INTO users (firebase_uid, display_name, email, avatar_url) VALUES ($1, $2, $3, $4) ON CONFLICT (firebase_uid) DO NOTHING",
                    uid,
                    profile.display_name.as_deref(),
                    profile.email.as_deref(),
                    profile.avatar_url.as_deref()
                )
                .execute(&mut *tx),
            )
            .await
            .map_err(unavailable)?;
            let r = bounded(
                t,
                sqlx::query!(
                    "SELECT id, display_name, email, avatar_url, language, currency, notifications_enabled FROM users WHERE firebase_uid = $1",
                    uid
                )
                .fetch_one(&mut *tx),
            )
            .await
            .map_err(unavailable)?;
            bounded(t, tx.commit()).await.map_err(unavailable)?;
            Ok(user(
                r.id,
                r.display_name,
                r.email,
                r.avatar_url,
                r.language,
                r.currency,
                r.notifications_enabled,
            ))
        })
    }

    fn update_preferences<'a>(
        &'a self,
        user_id: [u8; 16],
        patch: &'a PreferencesPatch,
    ) -> AccountFuture<'a, User> {
        Box::pin(async move {
            let r = bounded(
                self.timeout,
                sqlx::query!(
                    "UPDATE users SET language = COALESCE($2, language), currency = COALESCE($3, currency), notifications_enabled = COALESCE($4, notifications_enabled) WHERE id = $1 RETURNING id, display_name, email, avatar_url, language, currency, notifications_enabled",
                    Uuid::from_bytes(user_id),
                    patch.language.as_deref(),
                    patch.currency.as_deref(),
                    patch.notifications_enabled
                )
                .fetch_optional(&self.pool),
            )
            .await
            .map_err(unavailable)?
            // The row is gone (deleted since the extractor ran): treat as deleted.
            .ok_or(AccountError::Deleted)?;
            Ok(user(
                r.id,
                r.display_name,
                r.email,
                r.avatar_url,
                r.language,
                r.currency,
                r.notifications_enabled,
            ))
        })
    }
}
