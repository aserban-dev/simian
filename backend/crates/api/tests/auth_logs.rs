//! Story 4-2 FR-8.AC-5: no request outcome logs the token, UID, marker or email.
//! Alone in its binary so no parallel test caches these callsites as disabled (T-5).
//! No database needed.

mod support;

use std::io;
use std::sync::{Arc, Mutex};

use simian_api::telemetry::json_layer;
use simian_domain::account::TokenError;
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
async fn story_4_2_ac5_logs_never_carry_token_uid_marker_or_email() {
    let captured = Captured::default();
    let sink = captured.clone();
    let _guard = tracing_subscriber::registry()
        .with(json_layer(move || sink.clone()))
        .set_default();

    let accounts = Arc::new(MemoryAccounts::default());
    let state = state(dead_pool(), auth(source(), accounts.clone()));
    let uid = "uid-secret-1";
    let good = token(uid);
    let bad = keys().other.sign(&header(KID), &claims(uid));
    accounts.mark_deleted(marker_key().marker("uid-deleted"));
    let gone = token("uid-deleted");
    call_bearer(&state, "GET", "/me", &good, None).await;
    call_bearer(&state, "GET", "/me", &bad, None).await;
    call_bearer(&state, "GET", "/me", &gone, None).await;
    call(&state, "GET", "/me", None, None).await;

    let text = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(
        text.contains("auth_rejected"),
        "rejections are logged: {text}"
    );
    // Each rejection logs its TokenError code (C-10), the only failure detail.
    for code in [
        TokenError::BadSignature.code(),
        TokenError::Deleted.code(),
        TokenError::Missing.code(),
    ] {
        assert!(
            text.contains(&format!("\"error_code\":\"{code}\"")),
            "missing error_code {code}: {text}"
        );
    }
    let marker_hex: String = marker_key()
        .marker(uid)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    for secret in [
        good.as_str(),
        bad.as_str(),
        gone.as_str(),
        uid,
        "uid-deleted",
        "ada@example.test",
        "Ada Example",
        marker_hex.as_str(),
    ] {
        assert!(!text.contains(secret), "log leaks {secret}");
    }
    for line in text.lines() {
        assert!(!line.contains("Bearer"));
    }
}
