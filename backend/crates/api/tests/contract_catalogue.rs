//! Story 1-3 AC-1 and AC-2: the catalogue operations, money and image fields,
//! and problem+json errors are defined in `backend/openapi/simian.yaml`.

use std::collections::BTreeSet;

use serde_json::Value;

const CATALOGUE: [&str; 3] = ["/categories", "/products", "/products/{id}"];

/// The AD-12 `code` set (ADR 0037).
const AD12_CODES: [&str; 10] = [
    "unauthenticated",
    "integrity_required",
    "not_found",
    "validation_failed",
    "price_changed",
    "card_declined",
    "geocode_no_match",
    "rate_limited",
    "unavailable",
    "internal",
];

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

fn schema<'a>(doc: &'a Value, name: &str) -> &'a Value {
    &doc["components"]["schemas"][name]
}

/// (name, resolved parameter) for every parameter of `GET path`.
fn params<'a>(doc: &'a Value, path: &str) -> Vec<(String, &'a Value)> {
    doc["paths"][path]["get"]["parameters"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|p| {
                    let p = resolve(doc, p);
                    (p["name"].as_str().expect("name").to_owned(), p)
                })
                .collect()
        })
        .unwrap_or_default()
}

fn param<'a>(doc: &'a Value, path: &str, name: &str) -> &'a Value {
    params(doc, path)
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("GET {path} has no `{name}` parameter"))
        .1
}

/// Every (schema name, property name, property) in `components.schemas`.
fn properties(doc: &Value) -> Vec<(String, String, &Value)> {
    let mut out = Vec::new();
    for (schema_name, schema) in doc["components"]["schemas"].as_object().expect("schemas") {
        if let Some(props) = schema.get("properties").and_then(Value::as_object) {
            for (prop, value) in props {
                out.push((schema_name.clone(), prop.clone(), value));
            }
        }
    }
    out
}

#[test]
fn ac1_catalogue_paths_are_public_get_only() {
    let doc = contract();
    for path in CATALOGUE {
        let item = &doc["paths"][path];
        assert!(item.is_object(), "{path} missing from the contract");
        let methods: Vec<_> = METHODS.iter().filter(|m| item.get(**m).is_some()).collect();
        assert_eq!(methods, [&"get"], "{path} must define GET only");
        assert_eq!(
            item["get"]["security"],
            Value::Array(vec![]),
            "GET {path} must be public (security: [])"
        );
        let ok = &item["get"]["responses"]["200"]["content"]["application/json"]["schema"];
        assert!(
            ok.get("$ref").is_some(),
            "GET {path} 200 must return a named schema"
        );
    }
}

#[test]
fn ac1_catalogue_responses_use_the_catalogue_schemas() {
    let doc = contract();
    for (path, expected) in [
        ("/categories", "#/components/schemas/CategoryList"),
        ("/products", "#/components/schemas/ProductPage"),
        ("/products/{id}", "#/components/schemas/ProductDetail"),
    ] {
        assert_eq!(
            doc["paths"][path]["get"]["responses"]["200"]["content"]["application/json"]["schema"]
                ["$ref"],
            expected,
            "GET {path}"
        );
    }
}

#[test]
fn ac1_every_catalogue_operation_takes_lang_en_or_es() {
    let doc = contract();
    for path in CATALOGUE {
        let lang = param(&doc, path, "lang");
        assert_eq!(lang["in"], "query", "{path}");
        assert_ne!(lang["required"], true, "lang is optional on {path}");
        assert_eq!(
            lang["schema"]["enum"],
            serde_json::json!(["en", "es"]),
            "{path}"
        );
    }
}

#[test]
fn ac1_products_filter_by_category_and_page_by_opaque_cursor() {
    let doc = contract();
    let category = param(&doc, "/products", "category");
    assert_eq!(category["in"], "query");
    // Required-ness is story 3-1's rule (category became optional); see
    // contract_search.rs ac1_category_is_an_optional_uuid_and_enums_are_named_schemas.
    assert_eq!(category["schema"]["format"], "uuid");

    let cursor = param(&doc, "/products", "cursor");
    assert_eq!(cursor["in"], "query");
    assert_ne!(cursor["required"], true, "first page has no cursor");
    assert_eq!(cursor["schema"]["type"], "string");
    assert!(
        cursor["schema"].get("format").is_none() && cursor["schema"].get("pattern").is_none(),
        "cursor is opaque: no format or pattern"
    );

    let page = schema(&doc, "ProductPage");
    let next = &page["properties"]["next_cursor"];
    assert_eq!(next["type"], "string");
    assert_eq!(
        next["nullable"], true,
        "next_cursor is null on the last page"
    );
}

#[test]
fn ac1_no_offset_pagination_parameter_exists() {
    let doc = contract();
    for path in doc["paths"].as_object().expect("paths").keys() {
        for (name, _) in params(&doc, path) {
            assert!(
                !["offset", "page", "skip", "page_number"].contains(&name.as_str()),
                "GET {path} has offset-style parameter `{name}` (AD-10)"
            );
        }
    }
}

#[test]
fn ac1_product_id_is_a_uuid_path_parameter() {
    let doc = contract();
    let id = param(&doc, "/products/{id}", "id");
    assert_eq!(id["in"], "path");
    assert_eq!(id["required"], true);
    assert_eq!(id["schema"]["format"], "uuid");
}

#[test]
fn ac1_money_is_eur_minor_int64() {
    let doc = contract();
    let mut money = 0;
    for (schema_name, prop, value) in properties(&doc) {
        // Amounts in an order's display currency (ADR 0034) are `*_display_minor`
        // or the request's `displayed_total_minor`.
        let display = prop.ends_with("_display_minor") || prop == "displayed_total_minor";
        // A `$ref` member (e.g. `Problem.price_change`, story 5-1) is an object, not an amount.
        let amount = value.get("$ref").is_none();
        if amount && (prop.contains("price") || prop.contains("amount") || prop.contains("total")) {
            assert!(
                prop.ends_with("_eur_minor") || display,
                "{schema_name}.{prop} holds money but is not *_eur_minor or *_display_minor (AD-4)"
            );
        }
        if display {
            assert_eq!(value["type"], "integer", "{schema_name}.{prop}");
            assert_eq!(value["format"], "int64", "{schema_name}.{prop}");
        }
        if prop.ends_with("_eur_minor") {
            money += 1;
            assert_eq!(value["type"], "integer", "{schema_name}.{prop}");
            assert_eq!(value["format"], "int64", "{schema_name}.{prop}");
        }
    }
    for name in ["ProductSummary", "ProductDetail"] {
        let props = &schema(&doc, name)["properties"];
        assert!(
            props["price_eur_minor"].is_object(),
            "{name}.price_eur_minor"
        );
        assert_ne!(
            props["price_eur_minor"]["nullable"], true,
            "{name} always has a price"
        );
        assert_eq!(
            props["original_price_eur_minor"]["nullable"], true,
            "{name}"
        );
    }
    assert!(
        money >= 4,
        "expected the price fields of both product schemas"
    );
}

#[test]
fn ac1_images_are_cdn_paths_not_urls() {
    let doc = contract();
    let image = schema(&doc, "CdnImage");
    for prop in ["thumbnail_path", "detail_path"] {
        assert_eq!(
            image["properties"][prop]["type"], "string",
            "CdnImage.{prop}"
        );
        assert!(
            image["required"]
                .as_array()
                .expect("required")
                .contains(&Value::from(prop)),
            "CdnImage.{prop} is required"
        );
    }
    for (schema_name, prop, value) in properties(&doc) {
        // Allowed URLs that are not R2 images: `Me.avatar_url` is the sign-in
        // provider's picture (story 4-1); `CreditItem.source_url` links to an
        // image's page at its source, which credits must show (FR-52.AC-1,
        // FR-60.AC-4).
        if matches!(
            (schema_name.as_str(), prop.as_str()),
            ("Me", "avatar_url") | ("CreditItem", "source_url")
        ) {
            continue;
        }
        assert!(
            !prop.ends_with("_url") && !prop.ends_with("_uri"),
            "{schema_name}.{prop}: images are R2 paths, not URLs (AD-10, FR-18.AC-1)"
        );
        assert!(
            !matches!(
                value["format"].as_str(),
                Some("uri" | "url" | "uri-reference")
            ),
            "{schema_name}.{prop} has a URL format"
        );
    }
    // Every image slot of the catalogue schemas points at CdnImage.
    for (name, prop) in [
        ("Category", "image"),
        ("Subcategory", "image"),
        ("ProductSummary", "primary_image"),
    ] {
        let slot = &schema(&doc, name)["properties"][prop];
        assert_eq!(
            slot["allOf"][0]["$ref"], "#/components/schemas/CdnImage",
            "{name}.{prop}"
        );
        assert_eq!(
            slot["nullable"], true,
            "{name}.{prop} is null when there is no image"
        );
    }
    assert_eq!(
        schema(&doc, "ProductDetail")["properties"]["images"]["items"]["$ref"],
        "#/components/schemas/CdnImage"
    );
}

#[test]
fn ac2_problem_code_enum_is_the_ad12_set() {
    let doc = contract();
    let codes: BTreeSet<&str> = schema(&doc, "ProblemCode")["enum"]
        .as_array()
        .expect("enum")
        .iter()
        .map(|v| v.as_str().expect("string code"))
        .collect();
    assert_eq!(codes, AD12_CODES.into_iter().collect());
}

#[test]
fn ac2_problem_has_the_rfc9457_members_and_a_code() {
    let doc = contract();
    let problem = schema(&doc, "Problem");
    let required: BTreeSet<&str> = problem["required"]
        .as_array()
        .expect("required")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert_eq!(
        required,
        BTreeSet::from(["type", "title", "status", "code"])
    );
    assert_eq!(
        problem["properties"]["code"]["$ref"],
        "#/components/schemas/ProblemCode"
    );
    assert_eq!(problem["properties"]["status"]["type"], "integer");
}

#[test]
fn ac2_every_error_response_is_problem_json() {
    let doc = contract();
    let mut checked = 0;
    for (path, item) in doc["paths"].as_object().expect("paths") {
        for method in METHODS {
            let Some(op) = item.get(method) else { continue };
            for (status, response) in op["responses"].as_object().expect("responses") {
                if !(status.starts_with('4') || status.starts_with('5')) {
                    continue;
                }
                let response = resolve(&doc, response);
                let content = response["content"]
                    .as_object()
                    .unwrap_or_else(|| panic!("{method} {path} {status} has no body"));
                let types: Vec<_> = content.keys().collect();
                assert_eq!(
                    types,
                    ["application/problem+json"],
                    "{method} {path} {status}"
                );
                assert_eq!(
                    content["application/problem+json"]["schema"]["$ref"],
                    "#/components/schemas/Problem",
                    "{method} {path} {status}"
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

#[test]
fn ac2_catalogue_operations_declare_their_errors() {
    let doc = contract();
    for path in CATALOGUE {
        let responses = &doc["paths"][path]["get"]["responses"];
        for status in ["400", "429", "500", "503"] {
            assert!(responses.get(status).is_some(), "GET {path} lacks {status}");
        }
    }
    for path in ["/products", "/products/{id}"] {
        assert_eq!(
            doc["paths"][path]["get"]["responses"]["404"]["$ref"],
            "#/components/responses/NotFound",
            "GET {path}"
        );
    }
}
