//! Story 7-1 AC-1..AC-3: `POST /me/devices`, `POST /me/devices/unregister`
//! and the `DeviceToken` body in `backend/openapi/simian.yaml`.

use serde_json::Value;

const DEVICE_PATHS: [&str; 2] = ["/me/devices", "/me/devices/unregister"];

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

fn post_op<'a>(doc: &'a Value, path: &str) -> &'a Value {
    let op = &doc["paths"][path]["post"];
    assert!(op.is_object(), "{path} has no post");
    op
}

fn absent_or_empty(node: Option<&Value>) -> bool {
    match node {
        None => true,
        Some(v) => v.as_array().is_some_and(Vec::is_empty),
    }
}

#[test]
fn ac1_device_paths_have_only_post_with_device_token_body_and_no_parameters() {
    let doc = contract();
    for path in DEVICE_PATHS {
        let item = doc["paths"][path].as_object().expect(path);
        let keys: Vec<&str> = item.keys().map(String::as_str).collect();
        assert_eq!(keys, ["post"], "{path}: {keys:?}");
        assert!(
            absent_or_empty(item.get("parameters")),
            "{path} path params"
        );

        let op = post_op(&doc, path);
        assert!(absent_or_empty(op.get("parameters")), "{path} op params");
        let body = &op["requestBody"];
        assert_eq!(body["required"], true, "{path}");
        let content = body["content"].as_object().expect("content");
        assert_eq!(content.len(), 1, "{path}");
        assert_eq!(
            content["application/json"]["schema"]["$ref"], "#/components/schemas/DeviceToken",
            "{path}"
        );
    }
    assert_eq!(
        post_op(&doc, "/me/devices")["operationId"],
        "registerDevice"
    );
    assert_eq!(
        post_op(&doc, "/me/devices/unregister")["operationId"],
        "unregisterDevice"
    );
    for path in doc["paths"].as_object().expect("paths").keys() {
        if path.starts_with("/me/devices") {
            assert!(!path.contains('{'), "{path}");
            assert!(!path.to_lowercase().contains("token"), "{path}");
        }
    }
}

#[test]
fn ac2_device_token_is_one_bounded_required_string() {
    let doc = contract();
    let schema = &doc["components"]["schemas"]["DeviceToken"];
    assert_eq!(schema["type"], "object");
    assert_eq!(schema["additionalProperties"], false);
    assert_eq!(schema["required"], serde_json::json!(["token"]));
    let props = schema["properties"].as_object().expect("properties");
    assert_eq!(props.len(), 1, "{props:?}");
    let token = &props["token"];
    assert_eq!(token["type"], "string");
    assert_eq!(token["minLength"], 1);
    assert_eq!(token["maxLength"], 4096);
    assert!(token.get("nullable").is_none());
}

#[test]
fn ac3_device_ops_are_authenticated_pending_and_answer_204() {
    let doc = contract();
    for path in DEVICE_PATHS {
        let op = post_op(&doc, path);
        let security = op["security"].as_array().expect("security");
        assert_eq!(security.len(), 1, "{path}");
        let req = security[0].as_object().expect("requirement");
        assert_eq!(req.len(), 2, "{path}");
        for scheme in ["bearerAuth", "appCheck"] {
            assert_eq!(req[scheme], serde_json::json!([]), "{path} {scheme}");
        }
        assert_eq!(op["x-simian-pending"], "7-2-push-backend", "{path}");

        let responses = &op["responses"];
        let r204 = responses["204"].as_object().expect("204");
        assert!(!r204.contains_key("content"), "{path} 204 has no body");
        assert!(responses.get("200").is_none(), "{path} no 200");
        for (code, name) in [
            ("400", "ValidationFailed"),
            ("401", "Unauthenticated"),
            ("429", "RateLimited"),
            ("500", "Internal"),
            ("503", "Unavailable"),
        ] {
            assert_eq!(
                responses[code]["$ref"],
                format!("#/components/responses/{name}"),
                "{path} {code}"
            );
        }
        let r429 = resolve(&doc, &responses["429"]);
        let h = resolve(&doc, &r429["headers"]["Retry-After"]);
        assert_eq!(h["required"], true, "{path}");
    }
}

#[test]
fn ac3_no_device_response_carries_a_token_or_user_id() {
    let doc = contract();
    for path in DEVICE_PATHS {
        let responses = post_op(&doc, path)["responses"]
            .as_object()
            .expect("responses");
        for (code, r) in responses {
            let r = resolve(&doc, r);
            for (_, media) in r
                .get("content")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
            {
                let schema = resolve(&doc, &media["schema"]);
                let props = schema["properties"].as_object().expect("properties");
                for key in ["token", "user_id", "uid", "id"] {
                    assert!(!props.contains_key(key), "{path} {code} {key}");
                }
            }
        }
    }
}
