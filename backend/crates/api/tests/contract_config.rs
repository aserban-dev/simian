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
        flags: Default::default(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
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
fn story_2_2_ac3_get_config_is_served_and_no_longer_pending() {
    let doc = contract();
    assert!(get_config(&doc).get("x-simian-pending").is_none());
    assert!(
        ROUTES
            .iter()
            .any(|r| r.method == "GET" && r.path == "/config")
    );
}

/// Dotted paths of a JSON body's leaves.
fn body_leaves(value: &Value, prefix: &str, out: &mut Vec<(String, Value)>) {
    match value.as_object() {
        Some(map) => {
            for (k, v) in map {
                let path = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                body_leaves(v, &path, out);
            }
        }
        None => out.push((prefix.to_owned(), value.clone())),
    }
}

async fn served_config() -> Value {
    let response = app(state())
        .oneshot(Request::get("/config").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = http_body_util::BodyExt::collect(response.into_body())
        .await
        .unwrap()
        .to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn story_2_2_ac3_get_config_serves_exactly_the_client_config_shape() {
    let doc = contract();
    let body = served_config().await;
    let mut got = Vec::new();
    body_leaves(&body, "", &mut got);
    let schema = config_schema(&doc);
    let want: BTreeSet<String> = leaves(&doc, schema, "")
        .into_iter()
        .map(|(p, _)| p)
        .collect();
    let got_paths: BTreeSet<String> = got.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(got_paths, want);
    for (path, value) in &got {
        if CLIENT_FLAGS.contains(&path.as_str()) {
            assert!(value.is_boolean(), "{path}");
        } else {
            let max = LIMITS.iter().find(|(k, _)| k == path).expect("limit key").1;
            let v = value.as_i64().expect("integer limit");
            assert!((1..=max).contains(&v), "{path}");
        }
    }
}

#[tokio::test]
async fn story_2_2_ac3_keys_with_unapproved_rows_are_forced_false() {
    use simian_api::config::client::{APPROVED, ROWS_BY_KEY};
    let body = served_config().await;
    let mut got = Vec::new();
    body_leaves(&body, "", &mut got);
    for key in CLIENT_FLAGS {
        let rows = ROWS_BY_KEY.get(key).expect("every client key is mapped");
        let value = &got.iter().find(|(p, _)| p == key).unwrap().1;
        if !rows.iter().all(|r| APPROVED.contains(r)) {
            assert_eq!(value, &Value::Bool(false), "{key} has an unapproved row");
        }
    }
}

#[test]
fn story_2_2_ac3_approved_keys_follow_their_flags() {
    use simian_api::config::client::{ROWS_BY_KEY, client_config};
    use simian_domain::flags::Flags;
    let approved: BTreeSet<String> = ROWS_BY_KEY.values().flatten().cloned().collect();
    let (flags, _) = Flags::from_rows([
        ("maps.enabled".to_string(), serde_json::json!(false)),
        ("ratelimit.user_burst".to_string(), serde_json::json!(7)),
    ]);
    let body = client_config(&flags, &ROWS_BY_KEY, &approved);
    let mut got = Vec::new();
    body_leaves(&body, "", &mut got);
    for (path, value) in got {
        match path.as_str() {
            "maps.enabled" => assert_eq!(value, Value::Bool(false)),
            "ratelimit.user_burst" => assert_eq!(value, serde_json::json!(7)),
            p if CLIENT_FLAGS.contains(&p) => assert_eq!(value, Value::Bool(true), "{p}"),
            p => {
                let max = LIMITS.iter().find(|(k, _)| *k == p).unwrap().1;
                assert_eq!(value, serde_json::json!(max), "{p}");
            }
        }
    }
}

/// The mobile adapters of AD-21.
const ADAPTERS: [&str; 11] = [
    "firebase_core",
    "auth",
    "auth_google",
    "auth_facebook",
    "auth_apple",
    "push",
    "integrity",
    "maps",
    "tips_apple",
    "tips_google",
    "images",
];

#[test]
fn story_2_2_ac3_client_integrations_map_every_key_and_adapter_to_rows() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../contract/client-integrations.yaml"
    ))
    .expect("contract/client-integrations.yaml");
    let doc: Value = serde_yaml_ng::from_str(&text).unwrap();
    let mapped = simian_api::config::client::rows_by_key(&text).expect("valid mapping");
    let keys: BTreeSet<&str> = mapped.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        BTreeSet::from(CLIENT_FLAGS),
        "one entry per client key"
    );
    let adapters = doc["adapters"].as_object().unwrap();
    let names: BTreeSet<&str> = adapters.keys().map(String::as_str).collect();
    assert_eq!(names, BTreeSet::from(ADAPTERS));
    for (name, rows) in adapters {
        assert!(!rows.as_array().unwrap().is_empty(), "{name} names no row");
    }
    let used: BTreeSet<&str> = doc["keys"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|v| v.as_array().unwrap().iter().map(|a| a.as_str().unwrap()))
        .collect();
    assert_eq!(used, BTreeSet::from(ADAPTERS), "every adapter has a key");
    assert_eq!(
        *simian_api::config::client::ROWS_BY_KEY,
        mapped,
        "the API embeds this file"
    );
}

#[test]
fn story_2_2_ac4_limit_defaults_equal_the_contract_maximums() {
    let doc = contract();
    let schema = config_schema(&doc);
    let leaves = leaves(&doc, schema, "");
    for (key, max) in simian_domain::flags::LIMITS {
        let (_, leaf) = leaves.iter().find(|(p, _)| p == key).expect(key);
        assert_eq!(leaf["maximum"].as_i64(), Some(max), "{key}");
    }
    assert_eq!(LIMITS, simian_domain::flags::LIMITS);
    assert_eq!(CLIENT_FLAGS, simian_domain::flags::CLIENT_SWITCHES);
}

#[test]
fn story_2_2_ac1_api_never_writes_flags_and_reloads_every_60_s() {
    assert_eq!(
        simian_api::config::flags::RELOAD_INTERVAL,
        Duration::from_secs(60)
    );
    fn scan(dir: &std::path::Path) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                scan(&path);
            } else {
                let text = std::fs::read_to_string(&path).unwrap();
                assert!(
                    [
                        "flags::set",
                        "INTO flags",
                        "UPDATE flags",
                        "DELETE FROM flags"
                    ]
                    .iter()
                    .all(|w| !text.contains(w)),
                    "{} writes flags",
                    path.display()
                );
            }
        }
    }
    scan(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src"
    )));
}
