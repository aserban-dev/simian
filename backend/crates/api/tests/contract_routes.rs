//! AC-4: the OpenAPI contract and the router serve the same path/method set.

use std::collections::BTreeSet;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::Value;
use simian_api::{AppState, ROUTES, app};
use tower::ServiceExt;

const METHODS: [&str; 8] = [
    "get", "put", "post", "delete", "patch", "head", "options", "trace",
];

fn contract() -> Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../openapi/simian.yaml"
    ))
    .expect("contract file");
    serde_yaml_ng::from_str(&text).expect("valid yaml")
}

/// (method, path, pending) for every operation in the contract.
fn operations(doc: &Value) -> Vec<(String, String, bool)> {
    let mut ops = Vec::new();
    for (path, item) in doc["paths"].as_object().expect("paths") {
        for method in METHODS {
            if let Some(op) = item.get(method) {
                ops.push((
                    method.to_uppercase(),
                    path.clone(),
                    op.get("x-simian-pending").is_some(),
                ));
            }
        }
    }
    ops
}

fn routes() -> BTreeSet<(String, String)> {
    ROUTES
        .iter()
        .map(|r| (r.method.to_string(), r.path.to_string()))
        .collect()
}

fn state() -> AppState {
    let timeout = Duration::from_millis(100);
    AppState {
        pool: simian_store::connect("postgres://simian@127.0.0.1:1/simian", timeout)
            .expect("valid url"),
        db_timeout: timeout,
        flags: Default::default(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
    }
}

#[test]
fn ac4_contract_is_openapi_303() {
    assert_eq!(contract()["openapi"], "3.0.3");
}

#[test]
fn ac4_served_operations_equal_router_routes() {
    let doc = contract();
    let ops = operations(&doc);
    let served: BTreeSet<_> = ops
        .iter()
        .filter(|(_, _, pending)| !pending)
        .map(|(m, p, _)| (m.clone(), p.clone()))
        .collect();
    let router = routes();
    let only_yaml: Vec<_> = served.difference(&router).collect();
    let only_router: Vec<_> = router.difference(&served).collect();
    assert!(
        only_yaml.is_empty() && only_router.is_empty(),
        "in the contract but not the router: {only_yaml:?}; in the router but not the contract: {only_router:?}"
    );
}

#[test]
fn ac4_pending_operations_are_not_routed() {
    let router = routes();
    let drifted: Vec<_> = operations(&contract())
        .into_iter()
        .filter(|(m, p, pending)| *pending && router.contains(&(m.clone(), p.clone())))
        .collect();
    assert!(
        drifted.is_empty(),
        "routed but still marked x-simian-pending (drop the marker): {drifted:?}"
    );
}

#[tokio::test]
async fn ac4_every_route_is_matched_and_other_methods_are_405() {
    for route in ROUTES {
        let (method, path) = (route.method, route.path);
        // A matched route never answers 404; probes answer 200 or 503.
        let response = app(state())
            .oneshot(
                Request::builder()
                    .method(Method::from_bytes(method.as_bytes()).unwrap())
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_ne!(response.status(), StatusCode::NOT_FOUND, "{method} {path}");
        assert_ne!(
            response.status(),
            StatusCode::METHOD_NOT_ALLOWED,
            "{method} {path}"
        );

        for other in ["GET", "POST", "PUT", "DELETE", "PATCH"] {
            if ROUTES.iter().any(|r| r.method == other && r.path == path) {
                continue;
            }
            let response = app(state())
                .oneshot(
                    Request::builder()
                        .method(other)
                        .uri(path)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(
                response.status(),
                StatusCode::METHOD_NOT_ALLOWED,
                "{other} {path}"
            );
        }
    }
}

#[tokio::test]
async fn ac4_pending_and_unknown_paths_are_404_from_the_router() {
    let mut paths: Vec<String> = operations(&contract())
        .into_iter()
        .filter(|(_, p, pending)| {
            // A pending method on a path another method serves is 405, checked above.
            *pending && !ROUTES.iter().any(|r| r.path == p.as_str())
        })
        .map(|(_, p, _)| p.replace("{id}", "00000000-0000-0000-0000-000000000000"))
        .collect();
    paths.push("/not-in-the-contract".to_owned());
    for path in paths {
        let response = app(state())
            .oneshot(Request::get(path.as_str()).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
    }
}
