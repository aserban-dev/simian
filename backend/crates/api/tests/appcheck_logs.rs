//! Story 4-3 (AD-13, C-9): an App Check rejection logs only `event = integrity_rejected`
//! and a stable `error_code`, never the token, app id or header. Alone in its binary so
//! no parallel test caches these callsites as disabled (T-5). No database needed.

mod support;

use std::io;
use std::sync::{Arc, Mutex};

use serde_json::json;
use simian_api::integrity::Integrity;
use simian_api::telemetry::json_layer;
use simian_integrations::appcheck::AppCheckVerifier;
use support::appcheck::{self as ac, with_integrity};
use support::auth::{self, MemoryAccounts, call_with, dead_pool};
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
async fn story_4_3_rejections_log_only_a_stable_error_code() {
    let captured = Captured::default();
    let sink = captured.clone();
    let _guard = tracing_subscriber::registry()
        .with(json_layer(move || sink.clone()))
        .set_default();

    let accounts = Arc::new(MemoryAccounts::default());
    let state = with_integrity(
        auth::state(dead_pool(), auth::auth(auth::source(), accounts)),
        ac::integrity(),
    );
    let bearer = format!("Bearer {}", auth::token("uid-ac-log"));
    let good = ac::token();
    let bad = ac::keys()
        .other
        .sign(&ac::header(ac::AC_KID), &ac::claims());
    let wrong_sub = ac::token_with("sub", json!("1:123456789012:ios:secret-app"));
    for t in [
        Some(good.as_str()),
        Some(bad.as_str()),
        Some(wrong_sub.as_str()),
        None,
    ] {
        call_with(&state, "GET", "/me", Some(&bearer), t, None).await;
    }
    // Keys unavailable: 503, logged as `integrity_unavailable` without the token.
    let failing = ac::source();
    failing.set_failing(true);
    let unavailable = with_integrity(
        state.clone(),
        Integrity {
            verifier: Some(Arc::new(AppCheckVerifier::new(
                ac::NUMBER,
                vec![ac::APP.to_owned()],
                failing,
            ))),
            ..ac::integrity()
        },
    );
    call_with(&unavailable, "GET", "/me", Some(&bearer), Some(&good), None).await;
    let unconfigured = with_integrity(
        state,
        Integrity {
            verifier: None,
            ..ac::integrity()
        },
    );
    call_with(
        &unconfigured,
        "GET",
        "/me",
        Some(&bearer),
        Some(&good),
        None,
    )
    .await;

    let text = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    for code in [
        "appcheck_bad_signature",
        "appcheck_bad_subject",
        "appcheck_missing",
        "appcheck_not_configured",
    ] {
        assert!(
            text.contains(&format!("\"error_code\":\"{code}\"")),
            "missing error_code {code}: {text}"
        );
    }
    let rejections = text
        .lines()
        .filter(|l| l.contains("\"event\":\"integrity_rejected\""))
        .count();
    assert_eq!(rejections, 4, "{text}");
    let unavailable_lines = text
        .lines()
        .filter(|l| l.contains("\"event\":\"integrity_unavailable\""))
        .collect::<Vec<_>>();
    assert_eq!(unavailable_lines.len(), 1, "{text}");
    assert!(
        unavailable_lines[0].contains("\"error_code\":\"appcheck_keys_unavailable\""),
        "{text}"
    );
    for secret in [
        good.as_str(),
        bad.as_str(),
        wrong_sub.as_str(),
        ac::APP,
        "secret-app",
        ac::NUMBER,
        "x-firebase-appcheck",
        "X-Firebase-AppCheck",
    ] {
        assert!(!text.contains(secret), "log leaks {secret}");
    }
}
