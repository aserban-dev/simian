//! Owner of `system_holds`, `system_blocks` and `system_throttle_events` (C-B2, AD-19);
//! the job runner prunes old throttle events through `prune_throttle_events`. Times cross this boundary as seconds
//! (`make_interval(secs => $n)`, `EXTRACT(EPOCH …)`), like `jobs` (AD-19, ADR 0043).
//! Every call has its own timeout (C-8).

use std::time::Duration;

use simian_domain::systems::{
    BlockReason, BoxFuture, StateError, System, SystemState, SystemStatus, THROTTLE_WINDOW,
};
use sqlx::PgPool;

use crate::{StoreError, bounded};

/// A block not yet announced to the owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockAnnouncement {
    pub system: String,
    pub reason_code: String,
}

/// A long hold not yet announced; `retry_at` is Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldAnnouncement {
    pub system: String,
    pub retry_at: i64,
}

fn secs(d: Duration) -> f64 {
    d.as_secs_f64()
}

fn from_secs(s: f64) -> Duration {
    if s.is_finite() && s > 0.0 {
        Duration::from_secs_f64(s)
    } else {
        Duration::ZERO
    }
}

/// Block and hold of one system, read in one statement.
pub async fn status(
    pool: &PgPool,
    timeout: Duration,
    system: &str,
) -> Result<(Option<String>, Option<f64>), StoreError> {
    let row = bounded(
        timeout,
        sqlx::query!(
            r#"SELECT (SELECT reason_code FROM system_blocks WHERE system = $1) AS "reason_code?", (SELECT EXTRACT(EPOCH FROM (hold_until - now()))::float8 FROM system_holds WHERE system = $1) AS "hold_secs?""#,
            system
        )
        .fetch_one(pool),
    )
    .await?;
    Ok((row.reason_code, row.hold_secs))
}

/// Sets the hold to `max(existing, now + wait)`; an upsert on an expired row starts a new
/// hold. Returns the seconds left.
pub async fn hold(
    pool: &PgPool,
    timeout: Duration,
    system: &str,
    wait_secs: f64,
    long: bool,
) -> Result<f64, StoreError> {
    bounded(
        timeout,
        sqlx::query_scalar!(
            r#"INSERT INTO system_holds (system, hold_until, long_hold) VALUES ($1, now() + make_interval(secs => $2), $3) ON CONFLICT (system) DO UPDATE SET hold_until = GREATEST(CASE WHEN system_holds.hold_until > now() THEN system_holds.hold_until ELSE EXCLUDED.hold_until END, EXCLUDED.hold_until), long_hold = EXCLUDED.long_hold OR (system_holds.hold_until > now() AND system_holds.long_hold), announced_at = CASE WHEN system_holds.hold_until > now() THEN system_holds.announced_at ELSE NULL END RETURNING EXTRACT(EPOCH FROM (hold_until - now()))::float8 AS "secs!""#,
            system,
            wait_secs,
            long
        )
        .fetch_one(pool),
    )
    .await
}

/// Inserts a throttle event; returns the events of `system` in the last `window_secs`,
/// this one included.
pub async fn record_throttle_event(
    pool: &PgPool,
    timeout: Duration,
    system: &str,
    window_secs: f64,
) -> Result<i64, StoreError> {
    bounded(
        timeout,
        sqlx::query_scalar!(
            r#"WITH ins AS (INSERT INTO system_throttle_events (system) VALUES ($1) RETURNING id) SELECT (SELECT count(*) FROM system_throttle_events WHERE system = $1 AND at > now() - make_interval(secs => $2)) + 1 AS "n!""#,
            system,
            window_secs
        )
        .fetch_one(pool),
    )
    .await
}

/// Deletes throttle events older than `older_than_secs`; returns how many.
pub async fn prune_throttle_events(
    pool: &PgPool,
    timeout: Duration,
    older_than_secs: f64,
) -> Result<u64, StoreError> {
    bounded(
        timeout,
        sqlx::query!(
            r#"DELETE FROM system_throttle_events WHERE at < now() - make_interval(secs => $1)"#,
            older_than_secs
        )
        .execute(pool),
    )
    .await
    .map(|r| r.rows_affected())
}

/// Blocks `system`; an existing block keeps its first reason and `since`.
pub async fn block(
    pool: &PgPool,
    timeout: Duration,
    system: &str,
    reason_code: &str,
) -> Result<(), StoreError> {
    bounded(
        timeout,
        sqlx::query!(
            r#"INSERT INTO system_blocks (system, reason_code) VALUES ($1, $2) ON CONFLICT (system) DO NOTHING"#,
            system,
            reason_code
        )
        .execute(pool),
    )
    .await
    .map(|_| ())
}

/// Removes the block of `system` (the owner's `simian-seed systems unblock`); true when
/// there was one.
pub async fn unblock(pool: &PgPool, timeout: Duration, system: &str) -> Result<bool, StoreError> {
    bounded(
        timeout,
        sqlx::query!(r#"DELETE FROM system_blocks WHERE system = $1"#, system).execute(pool),
    )
    .await
    .map(|r| r.rows_affected() > 0)
}

/// Marks every unannounced block announced and returns them; one statement, so replicas
/// announce each once.
pub async fn announce_blocks(
    pool: &PgPool,
    timeout: Duration,
) -> Result<Vec<BlockAnnouncement>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"UPDATE system_blocks SET announced_at = now() WHERE announced_at IS NULL RETURNING system AS "system!", reason_code AS "reason_code!""#
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| BlockAnnouncement {
            system: r.system,
            reason_code: r.reason_code,
        })
        .collect())
}

/// Marks every unannounced, still running long hold announced and returns them.
pub async fn announce_holds(
    pool: &PgPool,
    timeout: Duration,
) -> Result<Vec<HoldAnnouncement>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"UPDATE system_holds SET announced_at = now() WHERE announced_at IS NULL AND long_hold AND hold_until > now() RETURNING system AS "system!", EXTRACT(EPOCH FROM hold_until)::bigint AS "retry_at!""#
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| HoldAnnouncement {
            system: r.system,
            retry_at: r.retry_at,
        })
        .collect())
}

/// The [`SystemState`] port over PostgreSQL.
#[derive(Clone)]
pub struct PgSystemState {
    pool: PgPool,
    timeout: Duration,
}

impl PgSystemState {
    pub fn new(pool: PgPool, timeout: Duration) -> PgSystemState {
        PgSystemState { pool, timeout }
    }
}

impl SystemState for PgSystemState {
    fn status(&self, system: System) -> BoxFuture<'_, Result<SystemStatus, StateError>> {
        Box::pin(async move {
            let (reason, hold) = status(&self.pool, self.timeout, system.name())
                .await
                .map_err(|_| StateError)?;
            // An unknown stored code must still refuse the call.
            let blocked =
                reason.map(|code| BlockReason::parse(&code).unwrap_or(BlockReason::Http403));
            Ok(SystemStatus {
                blocked,
                hold_remaining: hold.map(from_secs).filter(|d| !d.is_zero()),
            })
        })
    }

    fn hold(
        &self,
        system: System,
        wait: Duration,
        long: bool,
    ) -> BoxFuture<'_, Result<Duration, StateError>> {
        Box::pin(async move {
            hold(&self.pool, self.timeout, system.name(), secs(wait), long)
                .await
                .map(from_secs)
                .map_err(|_| StateError)
        })
    }

    fn record_throttle_event(&self, system: System) -> BoxFuture<'_, Result<u32, StateError>> {
        Box::pin(async move {
            record_throttle_event(
                &self.pool,
                self.timeout,
                system.name(),
                secs(THROTTLE_WINDOW),
            )
            .await
            .map(|n| u32::try_from(n).unwrap_or(u32::MAX))
            .map_err(|_| StateError)
        })
    }

    fn block(&self, system: System, reason: BlockReason) -> BoxFuture<'_, Result<(), StateError>> {
        Box::pin(async move {
            block(&self.pool, self.timeout, system.name(), reason.code())
                .await
                .map_err(|_| StateError)
        })
    }
}
