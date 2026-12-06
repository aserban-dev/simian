//! Story 4-1 AC-1 and AC-2 (epics.md): `/me`, the auth security schemes, the
//! 401 `Unauthenticated` response and `Retry-After` on 429 in
//! `backend/openapi/simian.yaml`.

use serde_json::Value;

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

fn me_op<'a>(doc: &'a Value, method: &str) -> &'a Value {
    let op = &doc["paths"]["/me"][method];
    assert!(op.is_object(), "/me has no {method}");
    op
}

#[test]
fn ac1_me_has_get_patch_delete_secured_by_both_schemes() {
    let doc = contract();
    let methods: Vec<&str> = doc["paths"]["/me"]
        .as_object()
        .expect("/me")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(methods.len(), 3, "{methods:?}");
    for method in ["get", "patch", "delete"] {
        let op = me_op(&doc, method);
        let security = op["security"].as_array().expect("security");
        assert_eq!(security.len(), 1, "{method}");
        let req = security[0].as_object().expect("requirement");
        assert!(req.contains_key("bearerAuth") && req.contains_key("appCheck"));
        assert_eq!(req.len(), 2);
        assert!(op["x-simian-pending"].is_string(), "{method} pending");
    }
    assert_eq!(me_op(&doc, "get")["x-simian-pending"], "4-2-auth-extractor");
    assert_eq!(
        me_op(&doc, "patch")["x-simian-pending"],
        "4-2-auth-extractor"
    );
    assert_eq!(
        me_op(&doc, "delete")["x-simian-pending"],
        "9-1-delete-account-api"
    );

    let schemes = &doc["components"]["securitySchemes"];
    assert_eq!(schemes["bearerAuth"]["type"], "http");
    assert_eq!(schemes["bearerAuth"]["scheme"], "bearer");
    assert_eq!(schemes["appCheck"]["type"], "apiKey");
    assert_eq!(schemes["appCheck"]["in"], "header");
    assert_eq!(schemes["appCheck"]["name"], "X-Firebase-AppCheck");
}

#[test]
fn ac1_me_bodies_and_responses() {
    let doc = contract();
    assert!(me_op(&doc, "delete").get("requestBody").is_none());
    assert!(me_op(&doc, "delete")["responses"]["204"].is_object());
    assert_eq!(
        me_op(&doc, "patch")["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/MePatch"
    );
    for method in ["get", "patch"] {
        assert_eq!(
            me_op(&doc, method)["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/Me"
        );
    }
    assert!(me_op(&doc, "patch")["responses"]["400"].is_object());

    let me = &doc["components"]["schemas"]["Me"];
    let required: Vec<&str> = me["required"]
        .as_array()
        .expect("required")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for f in [
        "display_name",
        "email",
        "avatar_url",
        "language",
        "currency",
        "notifications_enabled",
    ] {
        assert!(required.contains(&f), "{f} required");
    }
    for f in ["display_name", "email", "avatar_url"] {
        assert_eq!(me["properties"][f]["nullable"], true, "{f} nullable");
    }
    let props = me["properties"].as_object().expect("props");
    assert!(!props.contains_key("id") && !props.contains_key("uid"));

    let patch = &doc["components"]["schemas"]["MePatch"];
    assert_eq!(patch["minProperties"], 1);
    assert!(patch.get("required").is_none());
    let keys: Vec<&str> = patch["properties"]
        .as_object()
        .expect("props")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys.len(), 3);
    for f in ["language", "currency", "notifications_enabled"] {
        assert!(keys.contains(&f), "{f}");
    }
    let currency = &doc["components"]["schemas"]["Currency"]["enum"];
    assert_eq!(currency, &serde_json::json!(["EUR", "USD", "GBP"]));
    let language = &doc["components"]["schemas"]["Language"]["enum"];
    assert_eq!(language, &serde_json::json!(["en", "es"]));

    // AD-20: no Apple path, and no Apple property on the /me bodies. The
    // `auth.providers.apple` kill switch of GET /config (story 2-1) is a client
    // flag, not an identity surface, so only the /me schemas are checked.
    for path in doc["paths"].as_object().expect("paths").keys() {
        assert!(!path.to_lowercase().contains("apple"), "{path}");
    }
    for name in ["Me", "MePatch", "Language", "Currency"] {
        let schema = &doc["components"]["schemas"][name];
        assert!(schema.is_object(), "{name}");
        if let Some(props) = schema.get("properties").and_then(Value::as_object) {
            for prop in props.keys() {
                assert!(!prop.to_lowercase().contains("apple"), "{name}.{prop}");
            }
        }
    }
}

#[test]
fn ac2_me_401_names_both_auth_codes_with_examples() {
    let doc = contract();
    for method in ["get", "patch", "delete"] {
        let r401 = resolve(&doc, &me_op(&doc, method)["responses"]["401"]);
        let desc = r401["description"].as_str().expect("description");
        assert!(desc.contains("unauthenticated") && desc.contains("integrity_required"));
        let content = &r401["content"]["application/problem+json"];
        assert_eq!(content["schema"]["$ref"], "#/components/schemas/Problem");
        let examples = content["examples"].as_object().expect("examples");
        let codes: Vec<&str> = examples
            .values()
            .filter_map(|e| e["value"]["code"].as_str())
            .collect();
        assert!(codes.contains(&"unauthenticated"), "{codes:?}");
        assert!(codes.contains(&"integrity_required"), "{codes:?}");
    }
}

#[test]
fn ac2_every_429_has_required_integer_retry_after() {
    let doc = contract();
    let mut seen = 0;
    for (_, item) in doc["paths"].as_object().expect("paths") {
        for (_, op) in item.as_object().expect("item") {
            if let Some(r) = op.get("responses").and_then(|r| r.get("429")) {
                let r = resolve(&doc, r);
                let h = resolve(&doc, &r["headers"]["Retry-After"]);
                assert_eq!(h["required"], true);
                assert_eq!(h["schema"]["type"], "integer");
                seen += 1;
            }
        }
    }
    assert!(seen >= 3);
}

#[test]
fn ac1_me_patch_fields_are_typed_preferences() {
    let doc = contract();
    let props = &doc["components"]["schemas"]["MePatch"]["properties"];
    assert_eq!(props["language"]["$ref"], "#/components/schemas/Language");
    assert_eq!(props["currency"]["$ref"], "#/components/schemas/Currency");
    assert_eq!(props["notifications_enabled"]["type"], "boolean");
    let me = &doc["components"]["schemas"]["Me"]["properties"];
    assert_eq!(me["language"]["$ref"], "#/components/schemas/Language");
    assert_eq!(me["currency"]["$ref"], "#/components/schemas/Currency");
    assert_eq!(me["notifications_enabled"]["type"], "boolean");
}

/// Paths of the signed-in user's resources: `/me`, `/me/...` and the orders
/// (story 5-1). Every other path is public.
fn is_user_path(path: &str) -> bool {
    path == "/me" || path.starts_with("/me/") || path == "/orders" || path.starts_with("/orders/")
}

#[test]
fn ac1_auth_schemes_apply_only_to_me_not_globally() {
    let doc = contract();
    assert!(doc.get("security").is_none(), "no global security");
    // Authenticated review paths outside `/me` (story 8-1).
    let secured = ["/products/{id}/reviews/mine", "/reviews/{id}/report"];
    for (path, item) in doc["paths"].as_object().expect("paths") {
        for (method, op) in item.as_object().expect("item") {
            // `/me` and its sub-paths (stories 7-1, 8-1), the orders (story 5-1)
            // and the review paths above are authenticated.
            if !is_user_path(path) && !secured.contains(&path.as_str()) {
                let public = match op.get("security") {
                    None => true,
                    Some(s) => s.as_array().is_some_and(Vec::is_empty),
                };
                assert!(public, "{method} {path} is public");
            } else {
                assert_eq!(
                    op["security"],
                    serde_json::json!([{"bearerAuth": [], "appCheck": []}]),
                    "{method} {path} is authenticated"
                );
            }
        }
    }
}

#[test]
fn ac2_problem_code_enum_has_both_auth_codes() {
    let doc = contract();
    let codes: Vec<&str> = doc["components"]["schemas"]["ProblemCode"]["enum"]
        .as_array()
        .expect("enum")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(codes.contains(&"unauthenticated"), "{codes:?}");
    assert!(codes.contains(&"integrity_required"), "{codes:?}");
    assert!(codes.contains(&"rate_limited"), "{codes:?}");
}

#[test]
fn ac2_every_me_operation_has_401_and_429_with_retry_after() {
    let doc = contract();
    for method in ["get", "patch", "delete"] {
        let responses = &me_op(&doc, method)["responses"];
        assert_eq!(
            responses["401"]["$ref"], "#/components/responses/Unauthenticated",
            "{method}"
        );
        let r429 = resolve(&doc, &responses["429"]);
        assert!(r429.is_object(), "{method} has 429");
        let h = resolve(&doc, &r429["headers"]["Retry-After"]);
        assert_eq!(h["required"], true, "{method}");
        assert_eq!(h["schema"]["type"], "integer", "{method}");
    }
}
