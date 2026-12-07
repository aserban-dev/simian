//! The API's copy of the `flags` table (AD-15): loaded at startup and reloaded every
//! [`RELOAD_INTERVAL`]. The API never writes the table; `simian-seed flags set` does.

use std::sync::{Arc, RwLock};
use std::time::Duration;

use simian_domain::flags::Flags;
use simian_store::{PgPool, StoreError};
use tracing::warn;

/// How often the API rereads the `flags` table.
pub const RELOAD_INTERVAL: Duration = Duration::from_secs(60);

/// The current snapshot, shared by every request. Starts with the defaults.
#[derive(Clone, Default)]
pub struct FlagsCache(Arc<RwLock<Flags>>);

impl FlagsCache {
    /// A copy of the current snapshot.
    pub fn snapshot(&self) -> Flags {
        match self.0.read() {
            Ok(flags) => flags.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        }
    }

    fn replace(&self, flags: Flags) {
        match self.0.write() {
            Ok(mut current) => *current = flags,
            Err(poisoned) => *poisoned.into_inner() = flags,
        }
    }
}

/// Reads the table once and replaces the snapshot. On error the previous snapshot stays.
/// Rows that fail validation are dropped (their keys keep the default) and logged.
pub async fn reload_once(
    pool: &PgPool,
    timeout: Duration,
    cache: &FlagsCache,
) -> Result<(), StoreError> {
    let rows = simian_store::flags::load_all(pool, timeout).await?;
    let (flags, dropped) = Flags::from_rows(rows);
    if dropped > 0 {
        warn!(event = "flags_invalid", error_code = "flag_invalid");
    }
    cache.replace(flags);
    Ok(())
}

/// Rereads the table every [`RELOAD_INTERVAL`] for the life of the process.
pub fn spawn_reloader(pool: PgPool, timeout: Duration, cache: FlagsCache) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(RELOAD_INTERVAL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        tick.tick().await; // The first tick is immediate; startup already loaded.
        loop {
            tick.tick().await;
            if let Err(e) = reload_once(&pool, timeout, &cache).await {
                warn!(event = "flags_reload_failed", error_code = e.code());
            }
        }
    });
}

/// Outbound kill switches read from the live snapshot (AD-15).
impl simian_integrations::http::Switches for FlagsCache {
    fn enabled(&self, system: simian_domain::systems::System) -> bool {
        self.snapshot().switch(&system.switch_key())
    }
}
