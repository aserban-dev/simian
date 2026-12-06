//! Story 2-1 AC-1 and AC-2: public `GET /config` in `backend/openapi/simian.yaml`
//! returns the AD-15 client key family and the AD-14 limit keys (ADR 0040),
//! and stays pending (not routed) until story 2-2 serves it.

use std::collections::BTreeSet;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::Value;
use simian_api::{AppState, ROUTES, app};
use tower::ServiceExt;

/// The AD-15 client flag keys (ADR 0040 §2).
const CLIENT_FLAGS: [&str; 10] = [
    "auth.enabled",
    "auth.providers.google",
    "auth.providers.facebook",
    "auth.providers.apple",
    "maps.enabled",
    "push.enabled",
    "tips.enabled",
    "reviews.write_enabled",
    "images.enabled",
    "integrity.enabled",
];

/// The limit keys and their AD-14 defaults, which are also their maximums.
const LIMITS: [(&str, i64); 4] = [
    ("ratelimit.user_per_minute", 120),
    ("ratelimit.user_burst", 30),
    ("ratelimit.orders_per_minute", 10),
    ("ratelimit.reviews_per_minute", 10),
];

fn contract() -> Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../openapi/simian.yaml"
    ))
    .expect("contract file");
    serde_yaml_ng::from_str(&text).expect("valid yaml")
}

/// Follows a local `$ref` (`#/a/b/c`) until a non-reference node is reached.
fn resolve<'a>(doc: &'a Value, node: &'a Value) -> &'a Value {
    let mut node = node;
    while let Some(reference) = node.get("$ref").and_then(Value::as_str) {
        let pointer = reference.strip_prefix('#').expect("local $ref");
        node = doc
            .pointer(pointer)
            .unwrap_or_else(|| panic!("dangling {reference}"));
    }
    node
}

fn get_config(doc: &Value) -> &Value {
    doc.pointer("/paths/~1config/get")
        .expect("GET /config is in the contract")
}

fn config_schema(doc: &Value) -> &Value {
    let schema = get_config(doc)
        .pointer("/responses/200/content/application~1json/schema")
        .expect("GET /config 200 has an application/json schema");
    resolve(doc, schema)
}

/// (dotted path, leaf schema) for every non-object leaf under `schema`.
fn leaves<'a>(doc: &'a Value, schema: &'a Value, prefix: &str) -> Vec<(String, &'a Value)> {
    let schema = resolve(doc, schema);
    match schema.get("properties").and_then(Value::as_object) {
        Some(props) => props
            .iter()
            .flat_map(|(name, child)| leaves(doc, child, &format!("{prefix}{name}.")))
            .collect(),
        None => vec![(prefix.trim_end_matches('.').to_owned(), schema)],
    }
}

/// Every object schema reachable from `schema`, with its dotted path.
fn objects<'a>(doc: &'a Value, schema: &'a Value, path: &str) -> Vec<(String, &'a Value)> {
    let schema = resolve(doc, schema);
    let Some(props) = schema.get("properties").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut out = vec![(path.to_owned(), schema)];
    for (name, child) in props {
        let child_path = if path.is_empty() {
            name.clone()
        } else {
            format!("{path}.{name}")
        };
        out.extend(objects(doc, child, &child_path));
    }
    out
}

fn state() -> AppState {
    let timeout = Duration::from_millis(100);
    AppState {
        pool: simian_store::connect("postgres://simian@127.0.0.1:1/simian", timeout)
            .expect("valid url"),
        db_timeout: timeout,
    }
}

#[test]
fn story_2_1_ac1_get_config_is_public_with_problem_json_errors() {
    let doc = contract();
    let op = get_config(&doc);
    assert_eq!(op["operationId"], "getConfig");
    assert_eq!(
        op["security"],
        Value::Array(Vec::new()),
        "GET /config must be public (security: [])"
    );
    for status in ["429", "500"] {
        let response = resolve(&doc, &op["responses"][status]);
        assert!(
            response
                .pointer("/content/application~1problem+json")
                .is_some(),
            "GET /config {status} must be application/problem+json"
        );
    }
}

#[test]
fn story_2_1_ac1_config_key_paths_are_the_ad15_client_family_and_limit_keys() {
    let doc = contract();
    let found: BTreeSet<String> = leaves(&doc, config_schema(&doc), "")
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    let expected: BTreeSet<String> = CLIENT_FLAGS
        .iter()
        .copied()
        .chain(LIMITS.iter().map(|(k, _)| *k))
        .map(str::to_owned)
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn story_2_1_ac1_config_has_no_server_only_systems_keys() {
    let doc = contract();
    let leaked: Vec<String> = leaves(&doc, config_schema(&doc), "")
        .into_iter()
        .map(|(path, _)| path)
        .filter(|path| path.starts_with("systems."))
        .collect();
    assert!(
        leaked.is_empty(),
        "server-family keys in /config: {leaked:?}"
    );
}

#[test]
fn story_2_1_ac1_client_flags_are_booleans() {
    let doc = contract();
    for (path, leaf) in leaves(&doc, config_schema(&doc), "") {
        if CLIENT_FLAGS.contains(&path.as_str()) {
            assert_eq!(leaf["type"], "boolean", "{path}");
        }
    }
}

#[test]
fn story_2_1_ac1_limit_keys_are_integers_bounded_by_the_ad14_defaults() {
    let doc = contract();
    let leaves = leaves(&doc, config_schema(&doc), "");
    for (key, default) in LIMITS {
        let leaf = leaves
            .iter()
            .find(|(path, _)| path == key)
            .unwrap_or_else(|| panic!("{key} missing"))
            .1;
        assert_eq!(leaf["type"], "integer", "{key}");
        assert_eq!(leaf["minimum"].as_i64(), Some(1), "{key} minimum");
        assert_eq!(leaf["maximum"].as_i64(), Some(default), "{key} maximum");
    }
}

#[test]
fn story_2_1_ac1_every_config_key_is_required_and_not_nullable() {
    let doc = contract();
    for (path, object) in objects(&doc, config_schema(&doc), "") {
        let props: BTreeSet<&str> = object["properties"]
            .as_object()
            .expect("properties")
            .keys()
            .map(String::as_str)
            .collect();
        let required: BTreeSet<&str> = object["required"]
            .as_array()
            .unwrap_or_else(|| panic!("`{path}` has no required list"))
            .iter()
            .map(|v| v.as_str().expect("required name"))
            .collect();
        assert_eq!(required, props, "`{path}` must require every property");
    }
    for (path, leaf) in leaves(&doc, config_schema(&doc), "") {
        assert_ne!(leaf.get("nullable"), Some(&Value::Bool(true)), "{path}");
    }
}

#[test]
fn story_2_1_ac2_get_config_is_pending_story_2_2_and_not_routed() {
    let doc = contract();
    assert_eq!(get_config(&doc)["x-simian-pending"], "2-2-flags-config");
    assert!(
        !ROUTES.iter().any(|r| r.path == "/config"),
        "/config is routed; drop x-simian-pending in the same change"
    );
}

#[tokio::test]
async fn story_2_1_ac2_get_config_is_404_until_story_2_2_serves_it() {
    let response = app(state())
        .oneshot(Request::get("/config").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
