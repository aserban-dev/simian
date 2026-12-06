//! Owner of the `jobs` and `system_throttle_events` tables. Delays and ages are passed as
//! seconds and applied with `now() + make_interval(...)`, so no time crate is needed.
//! Every call has its own timeout (C-8).

use std::future::Future;
use std::time::Duration;

use sqlx::PgPool;
use uuid::Uuid;

use crate::StoreError;

/// A job row claimed by the runner (`state = 'sending'`).
#[derive(Debug, Clone, PartialEq)]
pub struct ClaimedJob {
    pub id: i64,
    pub kind: String,
    pub payload: serde_json::Value,
    pub attempts: i32,
    pub user_id: Option<Uuid>,
}

/// A job found stuck in `sending` by the reaper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StuckJob {
    pub id: i64,
    pub kind: String,
    pub attempts: i32,
}

async fn bounded<T>(
    timeout: Duration,
    call: impl Future<Output = Result<T, sqlx::Error>>,
) -> Result<T, StoreError> {
    match tokio::time::timeout(timeout, call).await {
        Ok(Ok(v)) => Ok(v),
        Ok(Err(sqlx::Error::PoolTimedOut)) | Err(_) => Err(StoreError::Timeout),
        Ok(Err(_)) => Err(StoreError::Unavailable),
    }
}

/// Adds a pending job due in `delay_secs`; returns its id.
pub async fn enqueue(
    pool: &PgPool,
    timeout: Duration,
    kind: &str,
    payload: &serde_json::Value,
    user_id: Option<Uuid>,
    delay_secs: f64,
) -> Result<i64, StoreError> {
    bounded(
        timeout,
        sqlx::query_scalar!(
            r#"INSERT INTO jobs (kind, payload, user_id, run_at) VALUES ($1, $2, $3, now() + make_interval(secs => $4)) RETURNING id AS "id!""#,
            kind,
            payload,
            user_id,
            delay_secs
        )
        .fetch_one(pool),
    )
    .await
}

/// Claims up to `limit` due pending jobs in one committed statement: each is `sending`
/// with `claimed_at` set before it is returned, and concurrent claims never overlap.
pub async fn claim_due(
    pool: &PgPool,
    timeout: Duration,
    limit: i64,
) -> Result<Vec<ClaimedJob>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"UPDATE jobs SET state = 'sending', claimed_at = now() WHERE id IN (SELECT id FROM jobs WHERE state = 'pending' AND run_at <= now() ORDER BY run_at, id LIMIT $1 FOR UPDATE SKIP LOCKED) RETURNING id AS "id!", kind AS "kind!", payload AS "payload!", attempts AS "attempts!", user_id"#,
            limit
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| ClaimedJob {
            id: r.id,
            kind: r.kind,
            payload: r.payload,
            attempts: r.attempts,
            user_id: r.user_id,
        })
        .collect())
}

/// Deletes a finished claimed job.
pub async fn delete(pool: &PgPool, timeout: Duration, id: i64) -> Result<(), StoreError> {
    bounded(
        timeout,
        sqlx::query!(
            r#"DELETE FROM jobs WHERE id = $1 AND state = 'sending'"#,
            id
        )
        .execute(pool),
    )
    .await
    .map(|_| ())
}

/// Ends a claimed job as `failed`; it is never claimed again.
pub async fn mark_failed(pool: &PgPool, timeout: Duration, id: i64) -> Result<(), StoreError> {
    bounded(
        timeout,
        sqlx::query!(
            r#"UPDATE jobs SET state = 'failed', claimed_at = NULL WHERE id = $1 AND state = 'sending'"#,
            id
        )
        .execute(pool),
    )
    .await
    .map(|_| ())
}

/// Puts a claimed job back to `pending`, due in `delay_secs`; adds `attempts_added` to `attempts`.
pub async fn reschedule(
    pool: &PgPool,
    timeout: Duration,
    id: i64,
    attempts_added: i32,
    delay_secs: f64,
) -> Result<(), StoreError> {
    bounded(
        timeout,
        sqlx::query!(
            r#"UPDATE jobs SET state = 'pending', claimed_at = NULL, attempts = attempts + $2, run_at = now() + make_interval(secs => $3) WHERE id = $1 AND state = 'sending'"#,
            id,
            attempts_added,
            delay_secs
        )
        .execute(pool),
    )
    .await
    .map(|_| ())
}

/// Takes over up to `limit` jobs that have been `sending` for more than `older_than_secs`.
/// Their `claimed_at` is renewed so concurrent reapers skip them.
pub async fn claim_stuck(
    pool: &PgPool,
    timeout: Duration,
    older_than_secs: f64,
    limit: i64,
) -> Result<Vec<StuckJob>, StoreError> {
    let rows = bounded(
        timeout,
        sqlx::query!(
            r#"UPDATE jobs SET claimed_at = now() WHERE id IN (SELECT id FROM jobs WHERE state = 'sending' AND claimed_at < now() - make_interval(secs => $1) ORDER BY id LIMIT $2 FOR UPDATE SKIP LOCKED) RETURNING id AS "id!", kind AS "kind!", attempts AS "attempts!""#,
            older_than_secs,
            limit
        )
        .fetch_all(pool),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| StuckJob {
            id: r.id,
            kind: r.kind,
            attempts: r.attempts,
        })
        .collect())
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
