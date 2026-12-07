//! AC-2: liveness and readiness probes.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::Value;
use simian_api::{AppState, app};
use tower::ServiceExt;

// Nothing listens on port 1, so connections are refused at once.
const UNREACHABLE_DB: &str = "postgres://simian@127.0.0.1:1/simian";

fn state(url: &str, timeout: Duration) -> AppState {
    AppState {
        pool: simian_store::connect(url, timeout).expect("valid url"),
        db_timeout: timeout,
        flags: Default::default(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
    }
}

async fn get(state: AppState, path: &str) -> axum::response::Response {
    app(state)
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

async fn assert_unavailable(response: axum::response::Response) {
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "application/problem+json"
    );
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["code"], "unavailable");
    assert_eq!(json["status"], 503);
    assert!(json["type"].is_string() && json["title"].is_string());
}

#[tokio::test]
async fn ac2_healthz_is_200_without_db() {
    let response = get(
        state(UNREACHABLE_DB, Duration::from_millis(200)),
        "/healthz",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn ac2_readyz_is_503_when_db_unreachable() {
    let response = get(state(UNREACHABLE_DB, Duration::from_millis(200)), "/readyz").await;
    assert_unavailable(response).await;
}

#[tokio::test]
async fn ac2_readyz_is_503_when_db_does_not_answer_in_time() {
    // A listener that accepts but never speaks the protocol: the ping times out.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let _hold = tokio::spawn(async move {
        let mut open = Vec::new();
        while let Ok((socket, _)) = listener.accept().await {
            open.push(socket);
        }
    });
    let url = format!("postgres://simian@127.0.0.1:{port}/simian?sslmode=disable");
    let response = get(state(&url, Duration::from_millis(100)), "/readyz").await;
    assert_unavailable(response).await;
}

/// Needs PostgreSQL in `DATABASE_URL` (C-B1); `sqlx::test` gives it a fresh database.
#[sqlx::test(migrations = false)]
async fn ac2_readyz_is_200_with_live_db(pool: simian_store::PgPool) {
    let state = AppState {
        pool,
        db_timeout: Duration::from_secs(5),
        flags: Default::default(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
    };
    let response = get(state, "/readyz").await;
    assert_eq!(response.status(), StatusCode::OK);
}
