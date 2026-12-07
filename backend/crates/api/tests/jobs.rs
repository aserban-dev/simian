//! Jobs runner and reaper (story 2-5). DB tests need `DATABASE_URL` (C-B1).

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use simian_api::jobs::{JobHandler, Runner};
use simian_domain::jobs::{JobKind, Outcome};
use simian_store::PgPool;
use simian_store::jobs::{ClaimedJob, claim_due, enqueue};
use sqlx::Row;

const T: Duration = Duration::from_secs(5);
const KINDS: [&str; 3] = ["push_stage", "marker_expire", "firebase_delete_user"];

struct Fixed(Outcome);

impl JobHandler for Fixed {
    fn handle<'a>(
        &'a self,
        _job: &'a ClaimedJob,
    ) -> Pin<Box<dyn Future<Output = Outcome> + Send + 'a>> {
        Box::pin(async move { self.0 })
    }
}

/// Records the row state the handler sees.
struct Probe {
    pool: PgPool,
    seen: Arc<Mutex<Vec<(String, bool)>>>,
}

impl JobHandler for Probe {
    fn handle<'a>(
        &'a self,
        job: &'a ClaimedJob,
    ) -> Pin<Box<dyn Future<Output = Outcome> + Send + 'a>> {
        Box::pin(async move {
            let row =
                sqlx::query("SELECT state, claimed_at IS NOT NULL AS c FROM jobs WHERE id = $1")
                    .bind(job.id)
                    .fetch_one(&self.pool)
                    .await
                    .unwrap();
            self.seen
                .lock()
                .unwrap()
                .push((row.get("state"), row.get("c")));
            Outcome::Done
        })
    }
}

fn runner(pool: &PgPool, handler: Option<Arc<dyn JobHandler>>) -> Runner {
    let mut handlers: HashMap<JobKind, Arc<dyn JobHandler>> = HashMap::new();
    if let Some(h) = handler {
        for k in KINDS {
            handlers.insert(JobKind::parse(k).unwrap(), h.clone());
        }
    }
    Runner::new(pool.clone(), T, handlers, Arc::new(|| 1.0))
}

async fn add(pool: &PgPool, kind: &str) -> i64 {
    enqueue(pool, T, kind, &serde_json::json!({}), None, 0.0)
        .await
        .unwrap()
}

/// `(state, attempts, seconds until run_at)` or `None` when the row is gone.
async fn row(pool: &PgPool, id: i64) -> Option<(String, i32, f64)> {
    sqlx::query(
        "SELECT state, attempts, EXTRACT(EPOCH FROM (run_at - now()))::float8 AS d FROM jobs WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
    .unwrap()
    .map(|r| (r.get("state"), r.get("attempts"), r.get("d")))
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_concurrent_claims_never_overlap(pool: PgPool) {
    let mut ids = Vec::new();
    for _ in 0..20 {
        ids.push(add(&pool, "marker_expire").await);
    }
    let (a, b) = tokio::join!(claim_due(&pool, T, 20), claim_due(&pool, T, 20));
    let (a, b) = (a.unwrap(), b.unwrap());
    let mut all: Vec<i64> = a.iter().chain(b.iter()).map(|j| j.id).collect();
    all.sort_unstable();
    assert_eq!(all, ids);
    let n: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM jobs WHERE state = 'sending' AND claimed_at IS NOT NULL",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(n, 20);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_claim_is_committed_before_the_handler_runs(pool: PgPool) {
    add(&pool, "push_stage").await;
    let seen = Arc::new(Mutex::new(Vec::new()));
    let probe = Probe {
        pool: pool.clone(),
        seen: seen.clone(),
    };
    let r = runner(&pool, Some(Arc::new(probe)));
    assert_eq!(r.run_once().await.unwrap(), 1);
    assert_eq!(*seen.lock().unwrap(), vec![("sending".to_string(), true)]);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_future_and_failed_jobs_are_not_claimed(pool: PgPool) {
    enqueue(
        &pool,
        T,
        "marker_expire",
        &serde_json::json!({}),
        None,
        3600.0,
    )
    .await
    .unwrap();
    let failed = add(&pool, "push_stage").await;
    sqlx::query("UPDATE jobs SET state = 'failed' WHERE id = $1")
        .bind(failed)
        .execute(&pool)
        .await
        .unwrap();
    assert!(claim_due(&pool, T, 10).await.unwrap().is_empty());
}

#[test]
fn ac2_runner_sources_do_not_name_delivery_semantics() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/jobs/mod.rs");
    let src = std::fs::read_to_string(path).unwrap();
    for word in [
        "PushStage",
        "MarkerExpire",
        "FirebaseDeleteUser",
        "AtMostOnce",
        "AtLeastOnce",
        "Delivery",
        "semantics",
        "push_stage",
        "marker_expire",
        "firebase_delete_user",
    ] {
        assert!(!src.contains(word), "runner source names {word}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_done_deletes_the_row(pool: PgPool) {
    let id = add(&pool, "marker_expire").await;
    runner(&pool, Some(Arc::new(Fixed(Outcome::Done))))
        .run_once()
        .await
        .unwrap();
    assert!(row(&pool, id).await.is_none());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_at_most_once_failure_is_failed_and_never_reclaimed(pool: PgPool) {
    let id = add(&pool, "push_stage").await;
    let r = runner(
        &pool,
        Some(Arc::new(Fixed(Outcome::Failed { retry_after: None }))),
    );
    assert_eq!(r.run_once().await.unwrap(), 1);
    assert_eq!(row(&pool, id).await.unwrap().0, "failed");
    assert_eq!(r.run_once().await.unwrap(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_at_least_once_failure_reschedules_and_counts(pool: PgPool) {
    let a = add(&pool, "marker_expire").await;
    let b = add(&pool, "firebase_delete_user").await;
    runner(
        &pool,
        Some(Arc::new(Fixed(Outcome::Failed { retry_after: None }))),
    )
    .run_once()
    .await
    .unwrap();
    for id in [a, b] {
        let (state, attempts, delay) = row(&pool, id).await.unwrap();
        assert_eq!((state.as_str(), attempts), ("pending", 1));
        // jitter 1.0, attempts 0: 30 s
        assert!((25.0..=31.0).contains(&delay), "delay {delay}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_failure_hint_sets_run_at(pool: PgPool) {
    let id = add(&pool, "marker_expire").await;
    let hint = Outcome::Failed {
        retry_after: Some(Duration::from_secs(600)),
    };
    runner(&pool, Some(Arc::new(Fixed(hint))))
        .run_once()
        .await
        .unwrap();
    let (state, attempts, delay) = row(&pool, id).await.unwrap();
    assert_eq!((state.as_str(), attempts), ("pending", 1));
    assert!((590.0..=601.0).contains(&delay), "delay {delay}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_unavailable_keeps_attempts(pool: PgPool) {
    let a = add(&pool, "push_stage").await;
    let b = add(&pool, "marker_expire").await;
    let u = Outcome::Unavailable {
        retry_after: Some(Duration::from_secs(120)),
    };
    runner(&pool, Some(Arc::new(Fixed(u))))
        .run_once()
        .await
        .unwrap();
    for id in [a, b] {
        let (state, attempts, delay) = row(&pool, id).await.unwrap();
        assert_eq!((state.as_str(), attempts), ("pending", 0));
        assert!((110.0..=121.0).contains(&delay), "delay {delay}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_missing_handler_is_unavailable(pool: PgPool) {
    let id = add(&pool, "marker_expire").await;
    runner(&pool, None).run_once().await.unwrap();
    let (state, attempts, _) = row(&pool, id).await.unwrap();
    assert_eq!((state.as_str(), attempts), ("pending", 0));
}

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Buf {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_reaper_handles_stuck_jobs_and_old_throttle_events(pool: PgPool) {
    let buf = Buf::default();
    let writer = buf.clone();
    let _guard = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_writer(move || writer.clone())
            .finish(),
    );
    let once = add(&pool, "push_stage").await;
    let again = add(&pool, "marker_expire").await;
    let fresh = add(&pool, "marker_expire").await;
    sqlx::query(
        "UPDATE jobs SET state = 'sending', claimed_at = now() - interval '11 minutes' WHERE id IN ($1, $2)",
    )
    .bind(once)
    .bind(again)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE jobs SET state = 'sending', claimed_at = now() - interval '1 minute' WHERE id = $1",
    )
    .bind(fresh)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO system_throttle_events (system, at) VALUES ('x', now() - interval '25 hours'), ('x', now() - interval '1 hour')",
    )
    .execute(&pool)
    .await
    .unwrap();

    let reaped = runner(&pool, None).reap_once().await.unwrap();
    assert_eq!(reaped.stuck, 2);
    assert_eq!(reaped.throttle_events_deleted, 1);
    assert_eq!(row(&pool, once).await.unwrap().0, "failed");
    let (state, attempts, delay) = row(&pool, again).await.unwrap();
    assert_eq!((state.as_str(), attempts), ("pending", 1));
    assert!((25.0..=31.0).contains(&delay), "delay {delay}");
    assert_eq!(row(&pool, fresh).await.unwrap().0, "sending");
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM system_throttle_events")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 1);
    let logs = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    assert!(logs.contains("job_stuck"), "{logs}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_jobs_table_has_the_spec_columns(pool: PgPool) {
    let cols: Vec<(String, String)> = sqlx::query_as(
        "SELECT column_name::text, is_nullable::text FROM information_schema.columns WHERE table_name = 'jobs'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let cols: HashMap<String, String> = cols.into_iter().collect();
    for (name, nullable) in [
        ("kind", "NO"),
        ("run_at", "NO"),
        ("payload", "NO"),
        ("attempts", "NO"),
        ("state", "NO"),
        ("claimed_at", "YES"),
        ("user_id", "YES"),
    ] {
        assert_eq!(cols.get(name).map(String::as_str), Some(nullable), "{name}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_claim_returns_payload_and_user_id(pool: PgPool) {
    let user = uuid::Uuid::from_u128(42);
    // `jobs.user_id` references `users` since story 4-2 (0009_users.sql).
    sqlx::query("INSERT INTO users (id, firebase_uid) VALUES ($1, 'uid-jobs')")
        .bind(user)
        .execute(&pool)
        .await
        .unwrap();
    let payload = serde_json::json!({"order": 7});
    let with = enqueue(&pool, T, "firebase_delete_user", &payload, Some(user), 0.0)
        .await
        .unwrap();
    let without = add(&pool, "marker_expire").await;
    let claimed = claim_due(&pool, T, 10).await.unwrap();
    let by_id: HashMap<i64, &ClaimedJob> = claimed.iter().map(|j| (j.id, j)).collect();
    assert_eq!(by_id[&with].user_id, Some(user));
    assert_eq!(by_id[&with].payload, payload);
    assert_eq!(by_id[&with].attempts, 0);
    assert_eq!(by_id[&without].user_id, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac1_claimed_jobs_are_not_claimed_again(pool: PgPool) {
    add(&pool, "marker_expire").await;
    assert_eq!(claim_due(&pool, T, 10).await.unwrap().len(), 1);
    assert!(claim_due(&pool, T, 10).await.unwrap().is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_at_least_once_has_no_attempt_cap_and_backoff_caps_at_1h(pool: PgPool) {
    let id = add(&pool, "marker_expire").await;
    sqlx::query("UPDATE jobs SET attempts = 1000 WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    runner(
        &pool,
        Some(Arc::new(Fixed(Outcome::Failed { retry_after: None }))),
    )
    .run_once()
    .await
    .unwrap();
    let (state, attempts, delay) = row(&pool, id).await.unwrap();
    assert_eq!((state.as_str(), attempts), ("pending", 1001));
    assert!((3590.0..=3601.0).contains(&delay), "delay {delay}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_failure_hint_is_capped_at_1h(pool: PgPool) {
    let id = add(&pool, "firebase_delete_user").await;
    let hint = Outcome::Failed {
        retry_after: Some(Duration::from_secs(5 * 3600)),
    };
    runner(&pool, Some(Arc::new(Fixed(hint))))
        .run_once()
        .await
        .unwrap();
    let (_, attempts, delay) = row(&pool, id).await.unwrap();
    assert_eq!(attempts, 1);
    assert!((3590.0..=3601.0).contains(&delay), "delay {delay}");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac3_unavailable_at_most_once_job_is_claimed_again_without_spending_an_attempt(
    pool: PgPool,
) {
    let id = add(&pool, "push_stage").await;
    let r = runner(
        &pool,
        Some(Arc::new(Fixed(Outcome::Unavailable { retry_after: None }))),
    );
    for _ in 0..3 {
        assert_eq!(r.run_once().await.unwrap(), 1);
        let (state, attempts, _) = row(&pool, id).await.unwrap();
        assert_eq!((state.as_str(), attempts), ("pending", 0));
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_reaper_ignores_pending_and_failed_jobs(pool: PgPool) {
    let pending = add(&pool, "marker_expire").await;
    let failed = add(&pool, "push_stage").await;
    sqlx::query(
        "UPDATE jobs SET claimed_at = now() - interval '2 hours', run_at = now() - interval '2 hours'",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE jobs SET state = 'failed' WHERE id = $1")
        .bind(failed)
        .execute(&pool)
        .await
        .unwrap();
    let reaped = runner(&pool, None).reap_once().await.unwrap();
    assert_eq!(reaped.stuck, 0);
    assert_eq!(row(&pool, pending).await.unwrap().1, 0);
    assert_eq!(row(&pool, failed).await.unwrap().0, "failed");
}

#[sqlx::test(migrations = "../../migrations")]
async fn ac4_stuck_at_least_once_job_keeps_retrying_with_capped_backoff(pool: PgPool) {
    let id = add(&pool, "firebase_delete_user").await;
    sqlx::query(
        "UPDATE jobs SET state = 'sending', attempts = 500, claimed_at = now() - interval '30 minutes' WHERE id = $1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    let reaped = runner(&pool, None).reap_once().await.unwrap();
    assert_eq!(reaped.stuck, 1);
    let (state, attempts, delay) = row(&pool, id).await.unwrap();
    assert_eq!((state.as_str(), attempts), ("pending", 501));
    assert!((3590.0..=3601.0).contains(&delay), "delay {delay}");
}
