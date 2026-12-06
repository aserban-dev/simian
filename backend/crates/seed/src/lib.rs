//! `simian-seed`: the only seeding code path (story 1-5). `api` never depends on this crate.

use std::time::Duration;

// Declared per AD-1 so the dependency direction is fixed before code uses them.
use simian_domain as _;
use simian_integrations as _;
use simian_store::{PgPool, StoreError};

pub mod config;
pub mod fixture;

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
    Store(#[from] StoreError),
}

impl SeedError {
    pub fn code(&self) -> &'static str {
        match self {
            SeedError::Fixture(e) => e.code(),
            SeedError::Store(e) => e.code(),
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
