//! Story 2-4 AC-3 (Eufrosina (QA)): the runner's announcements as JSON log lines.
//! Alone in its own test binary: a parallel test that hits the same log callsites with no
//! subscriber can make tracing cache them as disabled, which made this check flaky (T-5).
//! Needs `DATABASE_URL` (`#[sqlx::test]`).

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Map, Value};
use simian_api::jobs::Runner;
use simian_api::telemetry::{ALLOWED_FIELDS, json_layer};
use simian_domain::alerts::AlertEvent;
use simian_domain::systems::{BlockReason, System, SystemState};
use simian_store::PgPool;
use simian_store::systems::PgSystemState;
use tracing::subscriber::DefaultGuard;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

const T: Duration = Duration::from_secs(5);

fn state(pool: &PgPool) -> PgSystemState {
    PgSystemState::new(pool.clone(), T)
}

fn runner(pool: &PgPool) -> Runner {
    Runner::new(pool.clone(), T, HashMap::new(), Arc::new(|| 1.0))
}

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn install(&self) -> DefaultGuard {
        let sink = self.clone();
        tracing_subscriber::registry()
            .with(json_layer(move || sink.clone()))
            .set_default()
    }

    /// The captured lines whose `event` is one of the two system alerts.
    fn alerts(&self) -> Vec<Map<String, Value>> {
        let raw = String::from_utf8(self.0.lock().unwrap().clone()).unwrap();
        raw.lines()
            .filter_map(
                |l| match serde_json::from_str(l).expect("each line is JSON") {
                    Value::Object(m) => Some(m),
                    _ => None,
                },
            )
            .filter(|m| {
                matches!(
                    m.get("event").and_then(Value::as_str),
                    Some("external_system_blocked" | "external_system_throttled")
                )
            })
            .collect()
    }
}

fn str_of<'a>(m: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    m.get(key).and_then(Value::as_str)
}

// ---- AC-3: the runner's announcements ----

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac3_runner_logs_blocked_and_throttled_once_with_c9_fields(pool: PgPool) {
    let s = state(&pool);
    s.block(System::Fcm, BlockReason::Http451).await.unwrap();
    s.hold(System::Pixabay, Duration::from_secs(120), true)
        .await
        .unwrap();
    let hold_until: i64 = sqlx::query_scalar(
        "SELECT EXTRACT(EPOCH FROM hold_until)::bigint FROM system_holds WHERE system = 'pixabay'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    let cap = Captured::default();
    let _guard = cap.install();
    let r = runner(&pool);
    assert_eq!(r.announce_once().await.unwrap(), 2);
    assert_eq!(r.announce_once().await.unwrap(), 0);

    let lines = cap.alerts();
    assert_eq!(lines.len(), 2, "{lines:?}");
    let blocked: Vec<_> = lines
        .iter()
        .filter(|m| str_of(m, "event") == Some(AlertEvent::ExternalSystemBlocked.name()))
        .collect();
    assert_eq!(blocked.len(), 1);
    assert_eq!(str_of(blocked[0], "system"), Some("fcm"));
    assert_eq!(str_of(blocked[0], "reason_code"), Some("http_451"));
    let throttled: Vec<_> = lines
        .iter()
        .filter(|m| str_of(m, "event") == Some(AlertEvent::ExternalSystemThrottled.name()))
        .collect();
    assert_eq!(throttled.len(), 1);
    assert_eq!(str_of(throttled[0], "system"), Some("pixabay"));
    assert_eq!(
        throttled[0].get("retry_at").and_then(Value::as_i64),
        Some(hold_until)
    );
    for m in &lines {
        for k in m.keys() {
            assert!(ALLOWED_FIELDS.contains(&k.as_str()), "key {k} is not C-9");
        }
    }
}
