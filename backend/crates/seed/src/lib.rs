//! `simian-seed`: the only seeding code path (story 1-5). `api` never depends on this crate.

use std::time::Duration;

use simian_integrations::http::OutboundError;
use simian_store::{PgPool, StoreError};

pub mod config;
pub mod fixture;
pub mod flags;
pub mod generate;
pub mod images;
pub mod systems;
pub mod verify;

/// Timeout of applying pending migrations, matching the API's startup bound.
pub const MIGRATION_TIMEOUT: Duration = Duration::from_secs(300);

/// What a seed run wrote; printed as counts only (C-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeedCounts {
    pub categories: usize,
    pub products: usize,
    pub images: usize,
}

/// Why a seed run failed; [`SeedError::code`] is the only thing printed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SeedError {
    #[error(transparent)]
    Fixture(#[from] fixture::FixtureError),
    #[error(transparent)]
    Generate(#[from] generate::GenerateError),
    #[error(transparent)]
    Images(images::ImagesError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Verify(#[from] verify::VerifyError),
    /// `systems unblock` named a system that does not exist.
    #[error("unknown external system")]
    SystemUnknown,
    /// An outbound call was refused or throttled (ADR 0043 item 10): the image pipeline
    /// (story 11-3) and `verify` (story 11-4) return this.
    #[error("outbound call to {system} failed: {error}")]
    Outbound {
        system: &'static str,
        error: OutboundError,
    },
}

impl From<images::ImagesError> for SeedError {
    fn from(e: images::ImagesError) -> SeedError {
        match e {
            images::ImagesError::Outbound { system, error } => {
                SeedError::Outbound { system, error }
            }
            images::ImagesError::Store(e) => SeedError::Store(e),
            other => SeedError::Images(other),
        }
    }
}

impl SeedError {
    pub fn code(&self) -> &'static str {
        match self {
            SeedError::Fixture(e) => e.code(),
            SeedError::Generate(e) => e.code(),
            SeedError::Images(e) => e.code(),
            SeedError::Store(e) => e.code(),
            SeedError::Verify(e) => e.code(),
            SeedError::SystemUnknown => "system_unknown",
            SeedError::Outbound { error, .. } => error.code(),
        }
    }

    /// The process exit code: 3 for a blocked, unapproved or throttled system, else 1.
    pub fn exit_code(&self) -> u8 {
        match self {
            SeedError::Outbound {
                error:
                    OutboundError::Blocked
                    | OutboundError::NotApproved
                    | OutboundError::Throttled { .. },
                ..
            } => 3,
            _ => 1,
        }
    }

    /// The line printed on failure: the code, plus the system and `retry_at` (Unix
    /// seconds) for an outbound error.
    pub fn message(&self) -> String {
        match self {
            SeedError::Outbound { system, error } => {
                let mut m = format!("error {} system={system}", error.code());
                if let OutboundError::Throttled { retry_at } = error {
                    let at = retry_at
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs());
                    m.push_str(&format!(" retry_at={at}"));
                }
                m
            }
            other => format!("error {}", other.code()),
        }
    }
}

/// Validates the embedded fixture, applies pending migrations (advisory lock) and upserts
/// the fixture in one transaction. Running it again leaves identical rows.
pub async fn seed_fixture(pool: &PgPool, timeout: Duration) -> Result<SeedCounts, SeedError> {
    let seed = fixture::load()?;
    simian_store::migrate(pool, MIGRATION_TIMEOUT).await?;
    simian_store::catalogue::upsert_catalogue(pool, timeout, &seed).await?;
    Ok(SeedCounts {
        categories: seed.categories.len(),
        products: seed.products.len(),
        images: seed.products.iter().map(|p| p.images.len()).sum(),
    })
}

/// Generates the deterministic catalogue (story 11-1), applies pending migrations and upserts
/// it in one transaction. Running it again leaves identical rows.
pub async fn seed_generated(pool: &PgPool, timeout: Duration) -> Result<SeedCounts, SeedError> {
    let seed = generate::generate()?;
    simian_store::migrate(pool, MIGRATION_TIMEOUT).await?;
    simian_store::catalogue::upsert_catalogue(pool, timeout, &seed).await?;
    Ok(SeedCounts {
        categories: seed.categories.len(),
        products: seed.products.len(),
        images: seed.products.iter().map(|p| p.images.len()).sum(),
    })
}
