//! PostgreSQL adapters (sqlx). Each table has exactly one owning module here.

use std::future::Future;
use std::time::Duration;

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::PgPoolOptions;

pub mod addresses;
pub mod catalogue;
pub mod flags;
pub mod jobs;
pub mod systems;
pub mod users;

pub use sqlx::PgPool;

/// Forward-only migrations from `backend/migrations/`, embedded at build time.
/// `locking` stays at its default (`true`), so `run` holds `pg_advisory_lock`.
pub static MIGRATOR: Migrator = sqlx::migrate!("../../migrations");

/// Why a store call failed. Carries no URL or driver message, so it is safe to log as a code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    /// The call did not finish within its timeout (C-8).
    #[error("database call timed out")]
    Timeout,
    /// The database rejected the call or could not be reached.
    #[error("database unavailable")]
    Unavailable,
}

impl StoreError {
    /// Stable code for the `error_code` log field.
    pub fn code(self) -> &'static str {
        match self {
            StoreError::Timeout => "db_timeout",
            StoreError::Unavailable => "db_unavailable",
        }
    }
}

/// Runs one DB call bounded by `timeout` (C-8) and maps its error to a [`StoreError`].
pub(crate) async fn bounded<T>(
    timeout: Duration,
    call: impl Future<Output = Result<T, sqlx::Error>>,
) -> Result<T, StoreError> {
    match tokio::time::timeout(timeout, call).await {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(sqlx::Error::PoolTimedOut)) | Err(_) => Err(StoreError::Timeout),
        Ok(Err(_)) => Err(StoreError::Unavailable),
    }
}

/// Builds a lazy pool; no connection is opened until first use.
/// Acquiring a connection is bounded by `timeout`.
pub fn connect(database_url: &str, timeout: Duration) -> Result<PgPool, StoreError> {
    PgPoolOptions::new()
        .acquire_timeout(timeout)
        .connect_lazy(database_url)
        .map_err(|_| StoreError::Unavailable)
}

/// Checks the database answers `SELECT 1` within `timeout`.
/// Checked query (C-B5); its offline metadata is in `backend/.sqlx/`.
pub async fn ping(pool: &PgPool, timeout: Duration) -> Result<(), StoreError> {
    let query = sqlx::query_scalar!(r#"SELECT 1 AS "one!""#).fetch_one(pool);
    match tokio::time::timeout(timeout, query).await {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(sqlx::Error::PoolTimedOut)) | Err(_) => Err(StoreError::Timeout),
        Ok(Err(_)) => Err(StoreError::Unavailable),
    }
}

/// Applies pending migrations under the advisory lock, bounded by `timeout` (C-8),
/// so a held lock or a stuck statement fails startup instead of hanging it.
pub async fn migrate(pool: &PgPool, timeout: Duration) -> Result<(), StoreError> {
    match tokio::time::timeout(timeout, MIGRATOR.run(pool)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(MigrateError::Execute(sqlx::Error::PoolTimedOut))) | Err(_) => {
            Err(StoreError::Timeout)
        }
        Ok(Err(_)) => Err(StoreError::Unavailable),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac3_migrator_keeps_advisory_locking_on() {
        assert!(MIGRATOR.locking);
        assert!(MIGRATOR.iter().count() >= 1);
    }
}
