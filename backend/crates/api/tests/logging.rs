//! AC-4: every JSON log line carries only C-9 keys.

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::http::Request;
use serde_json::{Map, Value};
use simian_api::config::Config;
use simian_api::telemetry::{ALLOWED_FIELDS, json_layer};
use simian_api::{AppState, app};
use tower::ServiceExt;
use tracing::subscriber::DefaultGuard;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

const UNREACHABLE_DB: &str = "postgres://simian@127.0.0.1:1/simian";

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
    /// Installs the JSON layer for this thread; keep the guard alive while logging.
    fn install(&self) -> DefaultGuard {
        let sink = self.clone();
        tracing_subscriber::registry()
            .with(json_layer(move || sink.clone()))
            .set_default()
    }

    fn raw(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    fn lines(&self) -> Vec<Map<String, Value>> {
        self.raw()
            .lines()
            .map(
                |l| match serde_json::from_str(l).expect("each line is JSON") {
                    Value::Object(m) => m,
                    other => panic!("not an object: {other}"),
                },
            )
            .collect()
    }
}

fn assert_only_c9_keys(lines: &[Map<String, Value>]) {
    assert!(!lines.is_empty());
    for line in lines {
        for key in line.keys() {
            assert!(
                ALLOWED_FIELDS.contains(&key.as_str()),
                "key {key} in {line:?}"
            );
        }
        for key in ["ts", "level", "target"] {
            assert!(line.contains_key(key), "missing {key} in {line:?}");
        }
        if line["target"]
            .as_str()
            .is_some_and(|t| t.starts_with("simian"))
        {
            assert!(line.contains_key("event"), "missing event in {line:?}");
        }
    }
}

#[test]
fn ac4_drops_user_id_and_message() {
    let logs = Captured::default();
    {
        let _guard = logs.install();
        tracing::info!(
            event = "probe",
            user_id = "user-123",
            "free text with secret"
        );
    }
    let lines = logs.lines();
    assert_only_c9_keys(&lines);
    assert_eq!(lines[0]["event"], "probe");
    assert_eq!(lines[0]["level"], "INFO");
    assert!(!logs.raw().contains("user-123"));
    assert!(!logs.raw().contains("free text"));
}

#[test]
fn ac4_timestamp_is_rfc3339_utc_millis() {
    let logs = Captured::default();
    {
        let _guard = logs.install();
        tracing::info!(event = "probe");
    }
    let ts = logs.lines()[0]["ts"].as_str().unwrap().to_owned();
    assert_eq!(ts.len(), "2026-12-05T10:00:00.000Z".len(), "{ts}");
    assert!(ts.ends_with('Z') && ts.as_bytes()[10] == b'T', "{ts}");
}

#[tokio::test]
async fn ac4_request_log_uses_route_template_and_c9_keys() {
    let logs = Captured::default();
    let _guard = logs.install();
    let state = AppState {
        pool: simian_store::connect(UNREACHABLE_DB, Duration::from_millis(200)).unwrap(),
        db_timeout: Duration::from_millis(200),
        flags: Default::default(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
    };
    for path in ["/healthz?token=abc", "/readyz"] {
        app(state.clone())
            .oneshot(Request::get(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
    }
    let lines = logs.lines();
    assert_only_c9_keys(&lines);
    let requests: Vec<_> = lines
        .iter()
        .filter(|l| l.get("event") == Some(&Value::from("http_request")))
        .collect();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0]["route"], "/healthz");
    assert_eq!(requests[0]["method"], "GET");
    assert_eq!(requests[0]["status"], 200);
    assert_eq!(requests[1]["status"], 503);
    for r in &requests {
        assert!(r["request_id"].is_string() && r["duration_ms"].is_u64());
    }
    let ready = lines
        .iter()
        .find(|l| l.get("event") == Some(&Value::from("readiness_failed")))
        .unwrap();
    assert!(ready["error_code"].is_string());
    let raw = logs.raw();
    assert!(!raw.contains("token=abc") && !raw.contains("postgres://"));
}

#[tokio::test]
async fn ac4_startup_failure_logs_code_not_db_url() {
    let logs = Captured::default();
    let _guard = logs.install();
    let config = Config::from_lookup(|key| match key {
        "SIMIAN_DATABASE_URL" => Some(UNREACHABLE_DB.to_owned()),
        "SIMIAN_DB_TIMEOUT_MS" => Some("200".to_owned()),
        _ => None,
    })
    .unwrap();
    let result = simian_api::prepare(&config).await;
    assert!(
        matches!(result.err(), Some(simian_api::StartupError::Connect(_))),
        "expected a connect failure"
    );
    let lines = logs.lines();
    assert_only_c9_keys(&lines);
    let failed = lines
        .iter()
        .find(|l| l.get("event") == Some(&Value::from("startup_failed")))
        .unwrap();
    assert_eq!(failed["error_code"], "db_connect_failed");
    assert!(!logs.raw().contains("postgres://"));
}

#[tokio::test]
async fn ac4_readiness_timeout_logs_db_timeout_code() {
    // A listener that accepts but never speaks the protocol: the ping times out.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let _hold = tokio::spawn(async move {
        let mut open = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            open.push(socket);
        }
    });
    let logs = Captured::default();
    let _guard = logs.install();
    let url = format!("postgres://simian@127.0.0.1:{port}/simian?sslmode=disable");
    let state = AppState {
        pool: simian_store::connect(&url, Duration::from_millis(100)).unwrap(),
        db_timeout: Duration::from_millis(100),
        flags: Default::default(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
    };
    app(state)
        .oneshot(Request::get("/readyz").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let lines = logs.lines();
    let ready = lines
        .iter()
        .find(|l| l.get("event") == Some(&Value::from("readiness_failed")))
        .unwrap();
    assert_eq!(ready["error_code"], "db_timeout");
}

#[test]
fn ac4_service_filter_keeps_workspace_info_and_drops_foreign_info() {
    use tracing_subscriber::Layer;
    let logs = Captured::default();
    {
        let sink = logs.clone();
        let _guard = tracing_subscriber::registry()
            .with(json_layer(move || sink.clone()).with_filter(simian_api::telemetry::filter()))
            .set_default();
        tracing::info!(target: "simian_api::http", event = "kept_api");
        tracing::info!(target: "simian_integrations", event = "kept_integrations");
        tracing::info!(target: "hyper", event = "dropped");
    }
    let events: Vec<_> = logs.lines().iter().map(|l| l["event"].clone()).collect();
    assert_eq!(events, ["kept_api", "kept_integrations"]);
}
