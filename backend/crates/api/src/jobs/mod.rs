//! In-process jobs runner and reaper (AD-7, ADR 0032). Retry rules come only from
//! `simian_domain::jobs`; nothing here knows what a kind means.

use std::collections::HashMap;
use std::future::Future;
use std::hash::{BuildHasher, Hasher};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use simian_domain::alerts::AlertEvent;
use simian_domain::jobs::{
    self, JobKind, Outcome, POLL_INTERVAL, STUCK_AFTER, THROTTLE_RETENTION, Transition,
};
use simian_store::jobs::ClaimedJob;
use simian_store::{PgPool, StoreError};
use tracing::{info, warn};

/// Most jobs claimed or reaped per poll.
const BATCH: i64 = 50;

/// Runs one kind of job. Registered per kind; real handlers arrive in later stories.
pub trait JobHandler: Send + Sync {
    fn handle<'a>(
        &'a self,
        job: &'a ClaimedJob,
    ) -> Pin<Box<dyn Future<Output = Outcome> + Send + 'a>>;
}

/// Source of jitter in `[0, 1]`; injectable for tests (T-5).
pub type Jitter = Arc<dyn Fn() -> f64 + Send + Sync>;

/// Random jitter from the std hasher's per-instance random keys.
pub fn random_jitter() -> f64 {
    let bits = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

pub struct Runner {
    pool: PgPool,
    db_timeout: Duration,
    handlers: HashMap<JobKind, Arc<dyn JobHandler>>,
    jitter: Jitter,
}

/// What one reaper pass did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Reaped {
    pub stuck: usize,
    pub throttle_events_deleted: u64,
}

impl Runner {
    pub fn new(
        pool: PgPool,
        db_timeout: Duration,
        handlers: HashMap<JobKind, Arc<dyn JobHandler>>,
        jitter: Jitter,
    ) -> Runner {
        Runner {
            pool,
            db_timeout,
            handlers,
            jitter,
        }
    }

    /// Claims due jobs, runs each handler, applies the outcome. Returns how many ran.
    pub async fn run_once(&self) -> Result<usize, StoreError> {
        let claimed = simian_store::jobs::claim_due(&self.pool, self.db_timeout, BATCH).await?;
        let count = claimed.len();
        for job in claimed {
            let kind = JobKind::parse(&job.kind);
            let outcome = match kind.and_then(|k| self.handlers.get(&k)) {
                Some(handler) => handler.handle(&job).await,
                None => Outcome::Unavailable { retry_after: None },
            };
            let transition = match kind {
                Some(k) => jobs::decide(k, outcome, job.attempts, (self.jitter)()),
                None => Transition::Reschedule {
                    delay: Duration::ZERO,
                    count_attempt: false,
                },
            };
            self.apply(job.id, &job.kind, job.attempts, transition)
                .await;
        }
        Ok(count)
    }

    /// Takes over stuck `sending` jobs and prunes old throttle events.
    pub async fn reap_once(&self) -> Result<Reaped, StoreError> {
        let stuck = simian_store::jobs::claim_stuck(
            &self.pool,
            self.db_timeout,
            STUCK_AFTER.as_secs_f64(),
            BATCH,
        )
        .await?;
        for job in &stuck {
            info!(
                event = "job_stuck",
                job_kind = job.kind.as_str(),
                job_id = job.id,
                attempt = job.attempts,
            );
            let transition = match JobKind::parse(&job.kind) {
                Some(k) => jobs::reap(k, job.attempts, (self.jitter)()),
                None => Transition::MarkFailed,
            };
            self.apply(job.id, &job.kind, job.attempts, transition)
                .await;
        }
        let deleted = simian_store::systems::prune_throttle_events(
            &self.pool,
            self.db_timeout,
            THROTTLE_RETENTION.as_secs_f64(),
        )
        .await?;
        Ok(Reaped {
            stuck: stuck.len(),
            throttle_events_deleted: deleted,
        })
    }

    /// Logs each unannounced block and long hold once (S-5, ADR 0043 item 9). The
    /// store marks them announced in the same statement, so replicas announce once.
    pub async fn announce_once(&self) -> Result<usize, StoreError> {
        let blocks = simian_store::systems::announce_blocks(&self.pool, self.db_timeout).await?;
        for b in &blocks {
            info!(
                event = AlertEvent::ExternalSystemBlocked.name(),
                system = b.system.as_str(),
                reason_code = b.reason_code.as_str(),
            );
        }
        let holds = simian_store::systems::announce_holds(&self.pool, self.db_timeout).await?;
        for h in &holds {
            info!(
                event = AlertEvent::ExternalSystemThrottled.name(),
                system = h.system.as_str(),
                retry_at = h.retry_at,
            );
        }
        Ok(blocks.len() + holds.len())
    }

    async fn apply(&self, id: i64, kind: &str, attempts: i32, transition: Transition) {
        let result = match transition {
            Transition::Delete => simian_store::jobs::delete(&self.pool, self.db_timeout, id).await,
            Transition::MarkFailed => {
                info!(
                    event = "job_failed",
                    job_kind = kind,
                    job_id = id,
                    attempt = attempts,
                    error_code = "job_failed",
                );
                simian_store::jobs::mark_failed(&self.pool, self.db_timeout, id).await
            }
            Transition::Reschedule {
                delay,
                count_attempt,
            } => {
                if count_attempt {
                    info!(
                        event = "job_retry",
                        job_kind = kind,
                        job_id = id,
                        attempt = attempts.saturating_add(1),
                        error_code = "job_retry",
                    );
                }
                simian_store::jobs::reschedule(
                    &self.pool,
                    self.db_timeout,
                    id,
                    i32::from(count_attempt),
                    delay.as_secs_f64(),
                )
                .await
            }
        };
        if let Err(e) = result {
            warn!(
                event = "job_update_failed",
                job_kind = kind,
                job_id = id,
                error_code = e.code(),
            );
        }
    }
}

/// Spawns the poll loop: a run pass, a reaper pass and an announce pass every `POLL_INTERVAL`.
pub fn spawn(runner: Arc<Runner>) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(POLL_INTERVAL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            tick.tick().await;
            if let Err(e) = runner.run_once().await {
                warn!(event = "job_poll_failed", error_code = e.code());
            }
            if let Err(e) = runner.reap_once().await {
                warn!(event = "job_reap_failed", error_code = e.code());
            }
            if let Err(e) = runner.announce_once().await {
                warn!(event = "announce_failed", error_code = e.code());
            }
        }
    })
}
