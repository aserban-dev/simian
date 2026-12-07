//! Shared by the DB-backed HTTP tests: the contract, a minimal OpenAPI 3.0 schema
//! checker (C-B3) and a `GET` helper that validates every response against it.
#![allow(dead_code)]

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use simian_api::{AppState, app};
use simian_store::PgPool;
use tower::ServiceExt;

pub fn contract() -> Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../openapi/simian.yaml"
    ))
    .expect("contract file");
    serde_yaml_ng::from_str(&text).expect("valid yaml")
}

pub fn resolve<'a>(doc: &'a Value, node: &'a Value) -> &'a Value {
    let mut node = node;
    while let Some(r) = node.get("$ref").and_then(Value::as_str) {
        node = doc
            .pointer(r.strip_prefix('#').expect("local ref"))
            .expect("ref target");
    }
    node
}

/// Minimal OpenAPI 3.0 schema check: `$ref`, `allOf`, `nullable`, `type`, `format`
/// (uuid, int32, int64), `enum`, `required`, `properties` (no unknown members),
/// `items` and `additionalProperties`.
pub fn check(doc: &Value, schema: &Value, value: &Value, at: &str, errors: &mut Vec<String>) {
    let schema = resolve(doc, schema);
    if value.is_null() {
        if schema["nullable"] != true {
            errors.push(format!("{at}: null but not nullable"));
        }
        return;
    }
    if let Some(all) = schema["allOf"].as_array() {
        for s in all {
            check(doc, s, value, at, errors);
        }
    }
    if let Some(allowed) = schema["enum"].as_array()
        && !allowed.contains(value)
    {
        errors.push(format!("{at}: {value} not in enum"));
    }
    match schema["type"].as_str() {
        Some("object") => {
            let Some(obj) = value.as_object() else {
                return errors.push(format!("{at}: not an object"));
            };
            for r in schema["required"].as_array().into_iter().flatten() {
                if !obj.contains_key(r.as_str().unwrap()) {
                    errors.push(format!("{at}: missing {r}"));
                }
            }
            for (k, v) in obj {
                if let Some(p) = schema["properties"].get(k) {
                    check(doc, p, v, &format!("{at}.{k}"), errors);
                } else if let Some(extra) = schema.get("additionalProperties") {
                    check(doc, extra, v, &format!("{at}.{k}"), errors);
                } else {
                    errors.push(format!("{at}: unknown member {k}"));
                }
            }
        }
        Some("array") => match value.as_array() {
            Some(items) => {
                for (i, v) in items.iter().enumerate() {
                    check(doc, &schema["items"], v, &format!("{at}[{i}]"), errors);
                }
            }
            None => errors.push(format!("{at}: not an array")),
        },
        Some("string") => match value.as_str() {
            Some(s) if schema["format"] == "uuid" && uuid::Uuid::parse_str(s).is_err() => {
                errors.push(format!("{at}: not a uuid"))
            }
            Some(_) => {}
            None => errors.push(format!("{at}: not a string")),
        },
        Some("integer") => {
            let ok = match schema["format"].as_str() {
                Some("int32") => value.as_i64().is_some_and(|n| i32::try_from(n).is_ok()),
                _ => value.as_i64().is_some(),
            };
            if !ok {
                errors.push(format!("{at}: not an integer of its format"));
            }
        }
        Some("number") if !value.is_number() => errors.push(format!("{at}: not a number")),
        _ => {}
    }
}

/// Sends `GET uri`, checks the status and validates the body against the schema the
/// contract declares for `operation` and that status; returns the body.
pub async fn get(pool: &PgPool, operation: &str, uri: &str, status: StatusCode) -> Value {
    let state = AppState {
        pool: pool.clone(),
        db_timeout: Duration::from_secs(5),
        flags: Default::default(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
    };
    let response = app(state)
        .oneshot(Request::get(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), status, "{uri}");
    let content_type = response.headers()["content-type"]
        .to_str()
        .unwrap()
        .to_owned();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).expect("json body");

    let doc = contract();
    let op = &doc["paths"][operation]["get"];
    let declared = resolve(&doc, &op["responses"][status.as_str()]);
    let (media, entry) = declared["content"]
        .as_object()
        .and_then(|c| c.iter().next())
        .unwrap_or_else(|| panic!("{operation} declares no body for {status}"));
    assert_eq!(&content_type, media, "{uri}");
    let mut errors = Vec::new();
    check(&doc, &entry["schema"], &body, "$", &mut errors);
    assert!(errors.is_empty(), "{uri}: {errors:?}");
    body
}

pub mod appcheck;
pub mod auth;
