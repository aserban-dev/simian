//! Story 8-1 AC-1 and AC-2 (epics.md): the wishlist, review list, own review and
//! report operations in `backend/openapi/simian.yaml`.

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

fn op<'a>(doc: &'a Value, path: &str, method: &str) -> &'a Value {
    let op = &doc["paths"][path][method];
    assert!(op.is_object(), "{path} has no {method}");
    op
}

fn methods(doc: &Value, path: &str) -> Vec<String> {
    let mut m: Vec<String> = doc["paths"][path]
        .as_object()
        .unwrap_or_else(|| panic!("no {path}"))
        .keys()
        .cloned()
        .collect();
    m.sort();
    m
}

fn assert_secured(op: &Value, label: &str) {
    let security = op["security"].as_array().expect("security");
    assert_eq!(security.len(), 1, "{label}");
    let req = security[0].as_object().expect("requirement");
    assert!(req.contains_key("bearerAuth") && req.contains_key("appCheck"));
    assert_eq!(req.len(), 2, "{label}");
    assert_eq!(
        op["responses"]["401"]["$ref"], "#/components/responses/Unauthenticated",
        "{label} 401"
    );
    // A malformed uuid path parameter or lang is rejected with validation_failed.
    assert_eq!(
        op["responses"]["400"]["$ref"], "#/components/responses/ValidationFailed",
        "{label} 400"
    );
}

fn assert_common_errors(op: &Value, label: &str) {
    assert_eq!(
        op["responses"]["429"]["$ref"], "#/components/responses/RateLimited",
        "{label} 429"
    );
}

fn required(schema: &Value) -> Vec<&str> {
    schema["required"]
        .as_array()
        .expect("required")
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

#[test]
fn ac1_wishlist_paths_define_the_methods_secured_and_pending() {
    let doc = contract();
    assert_eq!(methods(&doc, "/me/wishlist"), ["get"]);
    assert_eq!(
        methods(&doc, "/me/wishlist/{product_id}"),
        ["delete", "get", "put"]
    );
    for (path, method) in [
        ("/me/wishlist", "get"),
        ("/me/wishlist/{product_id}", "get"),
        ("/me/wishlist/{product_id}", "put"),
        ("/me/wishlist/{product_id}", "delete"),
    ] {
        let o = op(&doc, path, method);
        let label = format!("{method} {path}");
        assert_secured(o, &label);
        assert_common_errors(o, &label);
        assert_eq!(o["x-simian-pending"], "8-2-wishlist-api", "{label}");
        assert!(o.get("requestBody").is_none(), "{label} has no body");
    }
}

#[test]
fn ac1_wishlist_product_id_is_a_uuid_path_parameter() {
    let doc = contract();
    for method in ["get", "put", "delete"] {
        let params = op(&doc, "/me/wishlist/{product_id}", method)["parameters"]
            .as_array()
            .expect("parameters");
        let p = params
            .iter()
            .map(|p| resolve(&doc, p))
            .find(|p| p["name"] == "product_id")
            .unwrap_or_else(|| panic!("{method} product_id"));
        assert_eq!(p["in"], "path");
        assert_eq!(p["required"], true);
        assert_eq!(p["schema"]["type"], "string");
        assert_eq!(p["schema"]["format"], "uuid");
    }
}

#[test]
fn ac1_wishlist_responses_follow_the_matrix() {
    let doc = contract();
    let list = op(&doc, "/me/wishlist", "get");
    assert_eq!(
        list["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/WishlistList"
    );
    let params = list["parameters"].as_array().expect("parameters");
    assert!(
        params
            .iter()
            .any(|p| p["$ref"] == "#/components/parameters/Lang")
    );

    let schema = &doc["components"]["schemas"]["WishlistList"];
    assert_eq!(required(schema), ["items"]);
    assert_eq!(
        schema["properties"]["items"]["items"]["$ref"],
        "#/components/schemas/ProductSummary"
    );

    let get = op(&doc, "/me/wishlist/{product_id}", "get");
    assert!(get["responses"]["204"].is_object());
    assert_eq!(
        get["responses"]["404"]["$ref"],
        "#/components/responses/NotFound"
    );
    let put = op(&doc, "/me/wishlist/{product_id}", "put");
    assert!(put["responses"]["204"].is_object());
    assert_eq!(
        put["responses"]["404"]["$ref"],
        "#/components/responses/NotFound"
    );
    let delete = op(&doc, "/me/wishlist/{product_id}", "delete");
    assert!(delete["responses"]["204"].is_object());
    assert!(delete["responses"].get("404").is_none());
}

#[test]
fn ac2_review_list_is_public_cursor_paged_and_pending() {
    let doc = contract();
    assert_eq!(methods(&doc, "/products/{id}/reviews"), ["get"]);
    let o = op(&doc, "/products/{id}/reviews", "get");
    let security = o["security"].as_array().expect("security");
    assert!(security.is_empty(), "public");
    assert_eq!(o["x-simian-pending"], "8-4-reviews-api");
    assert_common_errors(o, "list reviews");
    assert_eq!(
        o["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ReviewPage"
    );
    for code in ["400", "404"] {
        assert!(o["responses"][code].is_object(), "{code}");
    }
    let params = o["parameters"].as_array().expect("parameters");
    let names: Vec<&str> = params
        .iter()
        .map(|p| resolve(&doc, p))
        .filter_map(|p| p["name"].as_str())
        .collect();
    assert!(
        names.contains(&"id") && names.contains(&"cursor"),
        "{names:?}"
    );
    assert!(
        !names.contains(&"page") && !names.contains(&"offset"),
        "{names:?}"
    );
    let cursor = params
        .iter()
        .map(|p| resolve(&doc, p))
        .find(|p| p["name"] == "cursor")
        .expect("cursor");
    assert_eq!(cursor["in"], "query");
    assert_ne!(cursor["required"], true);

    let page = &doc["components"]["schemas"]["ReviewPage"];
    assert_eq!(required(page), ["items", "next_cursor"]);
    assert_eq!(
        page["properties"]["items"]["items"]["$ref"],
        "#/components/schemas/Review"
    );
    assert_eq!(page["properties"]["next_cursor"]["nullable"], true);
}

#[test]
fn ac2_review_schema_fields_bounds_and_no_user_identity() {
    let doc = contract();
    let review = &doc["components"]["schemas"]["Review"];
    let req = required(review);
    for f in [
        "id",
        "reviewer_label",
        "reviewer_key",
        "rating",
        "comment",
        "created_at",
    ] {
        assert!(req.contains(&f), "{f} required");
    }
    let props = review["properties"].as_object().expect("props");
    assert_eq!(props.len(), 6, "{:?}", props.keys().collect::<Vec<_>>());
    for key in props.keys() {
        let k = key.to_lowercase();
        for banned in ["user", "email", "avatar", "full_name", "name_full"] {
            assert!(!k.contains(banned), "Review.{key}");
        }
    }
    assert_eq!(props["id"]["format"], "uuid");
    assert_eq!(props["rating"]["type"], "integer");
    assert_eq!(props["rating"]["minimum"], 1);
    assert_eq!(props["rating"]["maximum"], 5);
    assert_eq!(props["comment"]["maxLength"], 1000);
    assert_eq!(props["created_at"]["format"], "date-time");
    assert_eq!(props["reviewer_label"]["type"], "string");
    assert_eq!(props["reviewer_key"]["type"], "string");
}

#[test]
fn ac2_own_review_read_and_upsert() {
    let doc = contract();
    let path = "/products/{id}/reviews/mine";
    assert_eq!(methods(&doc, path), ["get", "put"]);
    for method in ["get", "put"] {
        let o = op(&doc, path, method);
        assert_secured(o, method);
        assert_common_errors(o, method);
        assert_eq!(o["x-simian-pending"], "8-4-reviews-api", "{method}");
        assert_eq!(
            o["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
            "#/components/schemas/Review",
            "{method}"
        );
        assert_eq!(
            o["responses"]["404"]["$ref"], "#/components/responses/NotFound",
            "{method}"
        );
    }
    assert!(op(&doc, path, "get").get("requestBody").is_none());
    let put = op(&doc, path, "put");
    assert_eq!(
        put["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/ReviewInput"
    );
    assert_eq!(put["requestBody"]["required"], true);
    assert_eq!(
        put["responses"]["400"]["$ref"],
        "#/components/responses/ValidationFailed"
    );
    assert_eq!(
        put["responses"]["503"]["$ref"],
        "#/components/responses/Unavailable"
    );
    let desc = put["description"].as_str().expect("description");
    assert!(desc.contains("reviews.write_enabled"), "{desc}");
    assert!(desc.contains("10"), "{desc}");

    let input = &doc["components"]["schemas"]["ReviewInput"];
    let mut req = required(input);
    req.sort();
    assert_eq!(req, ["comment", "rating"]);
    let props = &input["properties"];
    assert_eq!(props["rating"]["minimum"], 1);
    assert_eq!(props["rating"]["maximum"], 5);
    assert_eq!(props["comment"]["minLength"], 1);
    assert_eq!(props["comment"]["maxLength"], 1000);
    assert_eq!(props.as_object().expect("props").len(), 2);
}

#[test]
fn ac2_report_is_secured_bodyless_and_pending() {
    let doc = contract();
    assert_eq!(methods(&doc, "/reviews/{id}/report"), ["post"]);
    let o = op(&doc, "/reviews/{id}/report", "post");
    assert_secured(o, "report");
    assert_common_errors(o, "report");
    assert_eq!(o["x-simian-pending"], "8-4-reviews-api");
    assert!(o.get("requestBody").is_none());
    assert!(o["responses"]["204"].is_object());
    assert_eq!(
        o["responses"]["404"]["$ref"],
        "#/components/responses/NotFound"
    );
    let desc = o["description"].as_str().expect("description");
    assert!(desc.contains("visible"), "{desc}");
    let id = o["parameters"]
        .as_array()
        .expect("parameters")
        .iter()
        .map(|p| resolve(&doc, p))
        .find(|p| p["name"] == "id")
        .expect("id");
    assert_eq!(id["in"], "path");
    assert_eq!(id["schema"]["format"], "uuid");
}

#[test]
fn ac2_review_list_is_newest_first_with_a_uuid_product_id() {
    let doc = contract();
    let o = op(&doc, "/products/{id}/reviews", "get");
    let text = format!(
        "{} {}",
        o["summary"].as_str().unwrap_or_default(),
        o["description"].as_str().unwrap_or_default()
    )
    .to_lowercase();
    assert!(text.contains("newest first"), "{text}");
    let id = o["parameters"]
        .as_array()
        .expect("parameters")
        .iter()
        .map(|p| resolve(&doc, p))
        .find(|p| p["name"] == "id")
        .expect("id");
    assert_eq!(id["in"], "path");
    assert_eq!(id["required"], true);
    assert_eq!(id["schema"]["format"], "uuid");
}

#[test]
fn ac2_no_review_or_wishlist_schema_exposes_a_user_id() {
    let doc = contract();
    let schemas = &doc["components"]["schemas"];
    for name in ["Review", "ReviewPage", "ReviewInput", "WishlistList"] {
        let props = schemas[name]["properties"]
            .as_object()
            .unwrap_or_else(|| panic!("{name} properties"));
        for key in props.keys() {
            let k = key.to_lowercase();
            assert!(
                !k.contains("user") && k != "uid" && !k.contains("owner"),
                "{name}.{key}"
            );
        }
    }
    // reviewer_key is an opaque string, never a uuid that could be a user id.
    assert_ne!(
        schemas["Review"]["properties"]["reviewer_key"]["format"],
        "uuid"
    );
}

#[test]
fn ac1_ac2_new_operations_are_pending_and_not_served() {
    let doc = contract();
    let pending: Vec<(&str, &str, &str)> = vec![
        ("/me/wishlist", "get", "8-2-wishlist-api"),
        ("/me/wishlist/{product_id}", "get", "8-2-wishlist-api"),
        ("/me/wishlist/{product_id}", "put", "8-2-wishlist-api"),
        ("/me/wishlist/{product_id}", "delete", "8-2-wishlist-api"),
        ("/products/{id}/reviews", "get", "8-4-reviews-api"),
        ("/products/{id}/reviews/mine", "get", "8-4-reviews-api"),
        ("/products/{id}/reviews/mine", "put", "8-4-reviews-api"),
        ("/reviews/{id}/report", "post", "8-4-reviews-api"),
    ];
    for (path, method, story) in pending {
        assert_eq!(op(&doc, path, method)["x-simian-pending"], story);
        let served = simian_api::ROUTES
            .iter()
            .any(|r| r.path == path && r.method.eq_ignore_ascii_case(method));
        assert!(!served, "{method} {path} must not be in ROUTES yet");
    }
}

#[test]
fn ac2_all_operation_ids_are_unique_and_openapi_stays_303() {
    let doc = contract();
    assert_eq!(doc["openapi"], "3.0.3");
    let mut ids = Vec::new();
    for (_, item) in doc["paths"].as_object().expect("paths") {
        let ops = item.as_object().expect("item").iter();
        for (_, o) in
            ops.filter(|(k, _)| ["get", "put", "post", "patch", "delete"].contains(&k.as_str()))
        {
            ids.push(o["operationId"].as_str().expect("operationId").to_string());
        }
    }
    let n = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), n, "operationIds are unique");
}
