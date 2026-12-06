//! `simian-seed flags set <key> <json-value>`: the only writer of the `flags` table
//! (AD-15, story 2-2). The key and value are validated against the catalogue in
//! `simian_domain::flags` before any database call.

use std::time::Duration;

use simian_domain::flags::{FlagError, validate};
use simian_store::{PgPool, StoreError};

/// Why `flags set` failed; [`FlagsError::code`] is the only thing printed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FlagsError {
    #[error(transparent)]
    Flag(#[from] FlagError),
    #[error(transparent)]
    Store(#[from] StoreError),
}

impl FlagsError {
    pub fn code(&self) -> &'static str {
        match self {
            FlagsError::Flag(e) => e.code(),
            FlagsError::Store(e) => e.code(),
        }
    }
}

/// Parses `raw` as JSON and checks it against the key's kind; nothing is written.
pub fn parse(key: &str, raw: &str) -> Result<serde_json::Value, FlagError> {
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|_| FlagError::Invalid)?;
    validate(key, &value)?;
    Ok(value)
}

/// Writes one validated flag. It never migrates the schema (a kill switch must not
/// change it); the API picks the value up at its next reload (at most 60 s).
pub async fn set(
    pool: &PgPool,
    timeout: Duration,
    key: &str,
    value: &serde_json::Value,
) -> Result<(), FlagsError> {
    validate(key, value)?;
    simian_store::flags::set(pool, timeout, key, value).await?;
    Ok(())
}
