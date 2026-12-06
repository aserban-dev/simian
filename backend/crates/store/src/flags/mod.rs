//! Owner of the `flags` table (AD-15). The API only reads it (`load_all`); only
//! `simian-seed flags set` writes it (`set`). Every call has its own timeout (C-8).

use std::time::Duration;

use sqlx::PgPool;

use crate::{StoreError, bounded};

/// Every row as `(key, value)`, ordered by key.
pub async fn load_all(
    pool: &PgPool,
    timeout: Duration,
) -> Result<Vec<(String, serde_json::Value)>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!("SELECT key, value FROM flags ORDER BY key").fetch_all(pool),
    )
    .await?;
    Ok(rows.into_iter().map(|r| (r.key, r.value)).collect())
}

/// Inserts or replaces one flag. Callers validate the key and value first
/// (`simian_domain::flags::validate`).
pub async fn set(
    pool: &PgPool,
    timeout: Duration,
    key: &str,
    value: &serde_json::Value,
) -> Result<(), StoreError> {
    bounded(
        timeout,
        sqlx::query!(
            "INSERT INTO flags (key, value) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value",
            key,
            value
        )
        .execute(pool),
    )
    .await?;
    Ok(())
}
