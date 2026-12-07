//! Story 4-4 (C-9): a refused call logs one `rate_limited` event carrying only
//! allowlisted fields (`reason_code` = bucket name), never the uid or the token.
//! Alone in its binary so no parallel test caches these callsites as disabled (T-5).
//! No database needed.

mod support;

use std::io;
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use simian_api::auth::Auth;
use simian_api::config::flags::FlagsCache;
use simian_api::ratelimit::{MonoClock, UserLimiter};
use simian_api::telemetry::{ALLOWED_FIELDS, json_layer};
use simian_domain::flags::Flags;
use support::auth::*;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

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

#[tokio::test]
async fn story_4_4_ac2_rate_limited_log_has_only_the_bucket_name() {
    let captured = Captured::default();
    let sink = captured.clone();
    let _guard = tracing_subscriber::registry()
        .with(json_layer(move || sink.clone()))
        .set_default();

    let limiter = UserLimiter::new(MonoClock::new(std::time::Duration::default));
    let mut state = state(
        dead_pool(),
        Auth {
            limiter: Arc::new(limiter),
            ..auth(source(), Arc::new(MemoryAccounts::default()))
        },
    );
    let (flags, _) = Flags::from_rows([("ratelimit.user_burst".to_string(), json!(1))]);
    state.flags = FlagsCache::new(flags);
    let uid = "uid-secret-limited";
    let t = token(uid);
    assert_eq!(
        call_bearer(&state, "GET", "/me", &t, None).await.status,
        200
    );
    assert_eq!(
        call_bearer(&state, "GET", "/me", &t, None).await.status,
        429
    );

    let text = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    let limited: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .filter(|v| v["event"] == "rate_limited")
        .collect();
    assert_eq!(limited.len(), 1, "{text}");
    assert_eq!(limited[0]["reason_code"], "general");
    for key in limited[0].as_object().unwrap().keys() {
        assert!(
            ALLOWED_FIELDS.contains(&key.as_str()),
            "key {key} is not C-9"
        );
    }
    for secret in [uid, t.as_str()] {
        assert!(!text.contains(secret), "log leaks {secret}");
    }
}
