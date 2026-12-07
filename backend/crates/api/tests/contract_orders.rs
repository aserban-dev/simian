//! Story 5-1 AC-1..AC-3 (epics.md): the addresses CRUD, `POST`/`GET /orders`,
//! `GET /orders/{id}` and the checkout problem responses in
//! `backend/openapi/simian.yaml` (C-2, ADR 0034).

use std::collections::BTreeSet;

use serde_json::Value;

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
    let s = &doc["components"]["schemas"][name];
    assert!(s.is_object(), "schema {name} missing");
    s
}

fn op<'a>(doc: &'a Value, path: &str, method: &str) -> &'a Value {
    let op = &doc["paths"][path][method];
    assert!(op.is_object(), "{method} {path} missing");
    op
}

fn methods(doc: &Value, path: &str) -> Vec<&'static str> {
    let item = &doc["paths"][path];
    assert!(item.is_object(), "{path} missing");
    METHODS
        .into_iter()
        .filter(|m| item.get(*m).is_some())
        .collect()
}

fn required(schema: &Value) -> BTreeSet<&str> {
    schema["required"]
        .as_array()
        .map(|r| r.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

fn prop_names(schema: &Value) -> BTreeSet<&str> {
    schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .map(String::as_str)
        .collect()
}

fn ok_schema<'a>(op: &'a Value, status: &str) -> &'a Value {
    &op["responses"][status]["content"]["application/json"]["schema"]["$ref"]
}

/// The resolved problem response for `status` and the `code` of its examples.
fn problem_example_codes<'a>(doc: &'a Value, op: &'a Value, status: &str) -> Vec<&'a str> {
    let response = resolve(doc, &op["responses"][status]);
    let content = &response["content"]["application/problem+json"];
    assert_eq!(
        content["schema"]["$ref"], "#/components/schemas/Problem",
        "{status}"
    );
    content["examples"]
        .as_object()
        .unwrap_or_else(|| panic!("{status} has no examples"))
        .values()
        .filter_map(|e| e["value"]["code"].as_str())
        .collect()
}

/// `pending` is the story key of the `x-simian-pending` marker, or `None` once served.
fn assert_secured_and_pending(doc: &Value, path: &str, method: &str, pending: Option<&str>) {
    let op = op(doc, path, method);
    let security = op["security"].as_array().expect("security");
    assert_eq!(security.len(), 1, "{method} {path}");
    let req = security[0].as_object().expect("requirement");
    assert_eq!(req.len(), 2, "{method} {path}");
    assert!(
        req.contains_key("bearerAuth") && req.contains_key("appCheck"),
        "{method} {path}"
    );
    assert_eq!(op["x-simian-pending"].as_str(), pending, "{method} {path}");
    let responses = &op["responses"];
    assert_eq!(
        responses["401"]["$ref"], "#/components/responses/Unauthenticated",
        "{method} {path}"
    );
    assert_eq!(
        responses["429"]["$ref"], "#/components/responses/RateLimited",
        "{method} {path}"
    );
    assert_eq!(
        responses["500"]["$ref"], "#/components/responses/Internal",
        "{method} {path}"
    );
}

fn assert_uuid(value: &Value, what: &str) {
    assert_eq!(value["type"], "string", "{what}");
    assert_eq!(value["format"], "uuid", "{what}");
}

fn assert_int64(value: &Value, what: &str) {
    assert_eq!(value["type"], "integer", "{what}");
    assert_eq!(value["format"], "int64", "{what}");
}

const TIMESTAMPS: [&str; 5] = [
    "created_at",
    "processing_at",
    "shipped_at",
    "out_for_delivery_at",
    "delivered_at",
];

const NEW_SCHEMAS: [&str; 15] = [
    "GeoPoint",
    "Address",
    "AddressCreate",
    "AddressPatch",
    "AddressList",
    "OrderLineRequest",
    "OrderCreate",
    "QuotedLine",
    "PriceChange",
    "Warehouse",
    "OrderAddress",
    "OrderLine",
    "Order",
    "OrderSummary",
    "OrderPage",
];

#[test]
fn ac1_addresses_paths_have_exactly_crud_methods_secured_and_served() {
    let doc = contract();
    assert_eq!(methods(&doc, "/me/addresses"), ["get", "post"]);
    assert_eq!(methods(&doc, "/me/addresses/{id}"), ["delete", "patch"]);
    for (path, method) in [
        ("/me/addresses", "get"),
        ("/me/addresses", "post"),
        ("/me/addresses/{id}", "patch"),
        ("/me/addresses/{id}", "delete"),
    ] {
        // Served since story 5-3.
        assert_secured_and_pending(&doc, path, method, None);
    }
}

#[test]
fn ac1_address_writes_declare_geocode_no_match_and_unavailable() {
    let doc = contract();
    for (path, method) in [("/me/addresses", "post"), ("/me/addresses/{id}", "patch")] {
        let op = op(&doc, path, method);
        assert_eq!(
            problem_example_codes(&doc, op, "422"),
            ["geocode_no_match"],
            "{method} {path}"
        );
        assert_eq!(
            op["responses"]["503"]["$ref"], "#/components/responses/Unavailable",
            "{method} {path}"
        );
        assert_eq!(
            op["responses"]["400"]["$ref"], "#/components/responses/ValidationFailed",
            "{method} {path}"
        );
        let desc = op["description"].as_str().expect("description");
        assert!(
            desc.contains("FR-33.AC-2"),
            "{method} {path} says when geocoding happens"
        );
    }
    let post = op(&doc, "/me/addresses", "post");
    assert_eq!(
        post["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/AddressCreate"
    );
    assert_eq!(ok_schema(post, "201"), "#/components/schemas/Address");
    let patch = op(&doc, "/me/addresses/{id}", "patch");
    assert_eq!(
        patch["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/AddressPatch"
    );
    assert_eq!(ok_schema(patch, "200"), "#/components/schemas/Address");
    assert_eq!(
        ok_schema(op(&doc, "/me/addresses", "get"), "200"),
        "#/components/schemas/AddressList"
    );
}

#[test]
fn ac1_address_patch_and_delete_404_and_delete_has_no_body() {
    let doc = contract();
    for method in ["patch", "delete"] {
        let op = op(&doc, "/me/addresses/{id}", method);
        assert_eq!(
            op["responses"]["404"]["$ref"], "#/components/responses/NotFound",
            "{method}"
        );
        let id = op["parameters"]
            .as_array()
            .expect("parameters")
            .iter()
            .map(|p| resolve(&doc, p))
            .find(|p| p["name"] == "id")
            .expect("id parameter");
        assert_eq!(id["in"], "path");
        assert_eq!(id["required"], true);
        assert_uuid(&id["schema"], "id");
    }
    let delete = op(&doc, "/me/addresses/{id}", "delete");
    assert!(delete.get("requestBody").is_none());
    assert!(delete["responses"]["204"].is_object());
    assert!(delete["responses"]["204"].get("content").is_none());
}

#[test]
fn ac1_address_schemas() {
    let doc = contract();
    let fields = ["name", "street", "city", "postcode", "country"];

    let address = schema(&doc, "Address");
    let mut expected: BTreeSet<&str> = fields.into_iter().collect();
    expected.extend(["id", "is_default", "location"]);
    assert_eq!(required(address), expected);
    assert_eq!(prop_names(address), expected, "no user id or other members");
    assert_uuid(&address["properties"]["id"], "Address.id");
    assert_eq!(address["properties"]["is_default"]["type"], "boolean");
    assert_eq!(
        address["properties"]["location"]["$ref"],
        "#/components/schemas/GeoPoint"
    );

    let create = schema(&doc, "AddressCreate");
    assert_eq!(required(create), fields.into_iter().collect());
    let patch = schema(&doc, "AddressPatch");
    assert!(patch.get("required").is_none());
    assert_eq!(patch["minProperties"], 1);
    for s in [create, patch] {
        let mut all: BTreeSet<&str> = fields.into_iter().collect();
        all.insert("is_default");
        assert_eq!(prop_names(s), all);
        for f in ["name", "street", "city", "postcode"] {
            assert_eq!(s["properties"][f]["minLength"], 1, "{f}");
        }
    }
    for s in ["Address", "AddressCreate", "AddressPatch", "OrderAddress"] {
        assert_eq!(
            schema(&doc, s)["properties"]["country"]["pattern"],
            "^[A-Z]{2}$",
            "{s}.country"
        );
    }

    let list = schema(&doc, "AddressList");
    assert_eq!(required(list), BTreeSet::from(["items"]));
    assert_eq!(prop_names(list), BTreeSet::from(["items"]), "no paging");
    assert_eq!(
        list["properties"]["items"]["items"]["$ref"],
        "#/components/schemas/Address"
    );

    let geo = schema(&doc, "GeoPoint");
    assert_eq!(required(geo), BTreeSet::from(["lat", "lng"]));
    for (f, bound) in [("lat", 90), ("lng", 180)] {
        let p = &geo["properties"][f];
        assert_eq!(p["type"], "number", "{f}");
        assert_eq!(p["format"], "double", "{f}");
        assert_eq!(p["minimum"], -bound, "{f}");
        assert_eq!(p["maximum"], bound, "{f}");
    }
}

#[test]
fn ac2_create_order_takes_idempotency_key_and_order_create() {
    let doc = contract();
    assert_eq!(methods(&doc, "/orders"), ["get", "post"]);
    assert_eq!(methods(&doc, "/orders/{id}"), ["get"]);
    for (path, method) in [
        ("/orders", "post"),
        ("/orders", "get"),
        ("/orders/{id}", "get"),
    ] {
        assert_secured_and_pending(&doc, path, method, Some("5-5-orders-api"));
    }

    let post = op(&doc, "/orders", "post");
    let key = post["parameters"]
        .as_array()
        .expect("parameters")
        .iter()
        .map(|p| resolve(&doc, p))
        .find(|p| p["name"] == "Idempotency-Key")
        .expect("Idempotency-Key parameter");
    assert_eq!(key["in"], "header");
    assert_eq!(key["required"], true);
    assert_uuid(&key["schema"], "Idempotency-Key");
    assert_eq!(post["requestBody"]["required"], true);
    assert_eq!(
        post["requestBody"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/OrderCreate"
    );
    for status in ["200", "201"] {
        assert_eq!(
            ok_schema(post, status),
            "#/components/schemas/Order",
            "{status}"
        );
    }
    let responses = &post["responses"];
    assert_eq!(
        responses["400"]["$ref"],
        "#/components/responses/ValidationFailed"
    );
    assert_eq!(responses["404"]["$ref"], "#/components/responses/NotFound");

    let create = schema(&doc, "OrderCreate");
    let fields = BTreeSet::from([
        "currency",
        "displayed_total_minor",
        "play_card_id",
        "address_id",
        "lines",
    ]);
    assert_eq!(required(create), fields);
    assert_eq!(prop_names(create), fields);
    let p = &create["properties"];
    assert_eq!(p["currency"]["$ref"], "#/components/schemas/Currency");
    assert_int64(&p["displayed_total_minor"], "displayed_total_minor");
    assert_eq!(p["displayed_total_minor"]["minimum"], 0);
    assert_eq!(p["play_card_id"]["$ref"], "#/components/schemas/PlayCardId");
    assert_uuid(&p["address_id"], "address_id");
    assert_eq!(p["lines"]["minItems"], 1);
    assert_eq!(p["lines"]["maxItems"], 50);
    assert_eq!(
        p["lines"]["items"]["$ref"],
        "#/components/schemas/OrderLineRequest"
    );

    let line = schema(&doc, "OrderLineRequest");
    assert_eq!(required(line), BTreeSet::from(["product_id", "quantity"]));
    assert_uuid(&line["properties"]["product_id"], "product_id");
    let q = &line["properties"]["quantity"];
    assert_eq!(q["type"], "integer");
    assert_eq!(q["format"], "int32");
    assert_eq!(q["minimum"], 1);
    assert_eq!(q["maximum"], 10);

    assert_eq!(
        schema(&doc, "PlayCardId")["enum"],
        serde_json::json!(["banana_bank", "jungle_gold", "coconut_club", "decline"])
    );
}

#[test]
fn ac2_create_order_declares_price_changed_and_card_declined() {
    let doc = contract();
    let post = op(&doc, "/orders", "post");
    assert_eq!(problem_example_codes(&doc, post, "402"), ["card_declined"]);
    assert_eq!(problem_example_codes(&doc, post, "409"), ["price_changed"]);

    // The 409 example carries a price_change with new lines and a total.
    let r409 = resolve(&doc, &post["responses"]["409"]);
    let example = r409["content"]["application/problem+json"]["examples"]
        .as_object()
        .expect("examples")
        .values()
        .next()
        .expect("example");
    let change = &example["value"]["price_change"];
    assert!(change["currency"].is_string());
    assert!(change["total_display_minor"].is_i64());
    let lines = change["lines"].as_array().expect("lines");
    assert!(!lines.is_empty());
    for line in lines {
        for f in [
            "product_id",
            "quantity",
            "unit_price_eur_minor",
            "unit_price_display_minor",
        ] {
            assert!(!line[f].is_null(), "example line has {f}");
        }
    }

    let problem = schema(&doc, "Problem");
    assert_eq!(
        problem["properties"]["price_change"]["$ref"],
        "#/components/schemas/PriceChange"
    );
    assert!(
        !required(problem).contains("price_change"),
        "price_change is optional"
    );
    let change = schema(&doc, "PriceChange");
    assert_eq!(
        required(change),
        BTreeSet::from(["currency", "lines", "total_display_minor"])
    );
    assert_eq!(
        change["properties"]["lines"]["items"]["$ref"],
        "#/components/schemas/QuotedLine"
    );
    assert_int64(
        &change["properties"]["total_display_minor"],
        "total_display_minor",
    );
    let quoted = schema(&doc, "QuotedLine");
    assert_eq!(
        required(quoted),
        BTreeSet::from([
            "product_id",
            "quantity",
            "unit_price_eur_minor",
            "unit_price_display_minor"
        ])
    );
}

#[test]
fn ac3_order_history_pages_by_opaque_cursor() {
    let doc = contract();
    let list = op(&doc, "/orders", "get");
    let params: Vec<&Value> = list["parameters"]
        .as_array()
        .expect("parameters")
        .iter()
        .map(|p| resolve(&doc, p))
        .collect();
    assert_eq!(params.len(), 1, "only a cursor, no offset or page (AD-10)");
    let cursor = params[0];
    assert_eq!(cursor["name"], "cursor");
    assert_eq!(cursor["in"], "query");
    assert_ne!(cursor["required"], true);
    assert_eq!(cursor["schema"]["type"], "string");
    assert!(cursor["schema"].get("format").is_none() && cursor["schema"].get("pattern").is_none());
    assert_eq!(ok_schema(list, "200"), "#/components/schemas/OrderPage");
    assert_eq!(
        list["responses"]["400"]["$ref"],
        "#/components/responses/ValidationFailed"
    );
    assert!(
        list["summary"]
            .as_str()
            .expect("summary")
            .contains("newest first")
    );

    let page = schema(&doc, "OrderPage");
    assert_eq!(required(page), BTreeSet::from(["items", "next_cursor"]));
    assert_eq!(page["properties"]["next_cursor"]["nullable"], true);
    assert_eq!(
        page["properties"]["items"]["items"]["$ref"],
        "#/components/schemas/OrderSummary"
    );

    let summary = schema(&doc, "OrderSummary");
    let mut expected: BTreeSet<&str> = TIMESTAMPS.into_iter().collect();
    expected.extend(["id", "number", "currency", "total_display_minor"]);
    assert_eq!(required(summary), expected);
    assert_eq!(prop_names(summary), expected);
}

#[test]
fn ac3_order_detail_has_origin_destination_timestamps_and_line_snapshots() {
    let doc = contract();
    let get = op(&doc, "/orders/{id}", "get");
    assert_eq!(ok_schema(get, "200"), "#/components/schemas/Order");
    assert_eq!(
        get["responses"]["404"]["$ref"],
        "#/components/responses/NotFound"
    );

    let order = schema(&doc, "Order");
    let mut expected: BTreeSet<&str> = TIMESTAMPS.into_iter().collect();
    expected.extend([
        "id",
        "number",
        "currency",
        "rate_ppm",
        "total_display_minor",
        "address",
        "origin",
        "destination",
        "lines",
    ]);
    assert_eq!(required(order), expected);
    assert_eq!(
        prop_names(order),
        expected,
        "no play card, stage or user id"
    );
    let p = &order["properties"];
    for t in TIMESTAMPS {
        assert_eq!(p[t]["type"], "string", "{t}");
        assert_eq!(p[t]["format"], "date-time", "{t}");
        assert_ne!(p[t]["nullable"], true, "{t}");
    }
    assert_eq!(p["number"]["pattern"], "^SIM-[0-9A-HJKMNP-TV-Z]{8}$");
    assert_int64(&p["rate_ppm"], "rate_ppm");
    assert_eq!(p["rate_ppm"]["minimum"], 1);
    assert_eq!(p["origin"]["$ref"], "#/components/schemas/Warehouse");
    assert_eq!(p["destination"]["$ref"], "#/components/schemas/GeoPoint");
    assert_eq!(p["address"]["$ref"], "#/components/schemas/OrderAddress");
    assert_eq!(
        p["lines"]["items"]["$ref"],
        "#/components/schemas/OrderLine"
    );
    let desc = order["description"].as_str().expect("description");
    assert!(desc.contains("out_for_delivery_at..delivered_at"));

    let warehouse = schema(&doc, "Warehouse");
    assert_eq!(required(warehouse), BTreeSet::from(["name", "location"]));
    assert_eq!(
        warehouse["properties"]["location"]["$ref"],
        "#/components/schemas/GeoPoint"
    );

    let line = schema(&doc, "OrderLine");
    let fields = BTreeSet::from([
        "product_id",
        "title",
        "image",
        "quantity",
        "unit_price_eur_minor",
        "unit_price_display_minor",
    ]);
    assert_eq!(required(line), fields);
    assert_eq!(prop_names(line), fields);
    let image = &line["properties"]["image"];
    assert_eq!(image["allOf"][0]["$ref"], "#/components/schemas/CdnImage");
    assert_eq!(image["nullable"], true);
    for f in ["unit_price_eur_minor", "unit_price_display_minor"] {
        assert_int64(&line["properties"][f], f);
    }
}

#[test]
fn ac2_ac3_no_card_details_stage_position_or_user_id_anywhere() {
    let doc = contract();
    for (name, s) in doc["components"]["schemas"].as_object().expect("schemas") {
        let Some(props) = s.get("properties").and_then(Value::as_object) else {
            continue;
        };
        for prop in props.keys() {
            let p = prop.to_lowercase();
            let card_data = [
                "card_number",
                "cvc",
                "cvv",
                "expir",
                "exp_month",
                "exp_year",
            ]
            .iter()
            .any(|b| p.contains(b))
                || p == "pan";
            assert!(!card_data, "{name}.{prop}: no card data (FR-22.AC-1)");
            assert!(p != "user_id" && p != "uid", "{name}.{prop}: no user id");
        }
        if NEW_SCHEMAS.contains(&name.as_str()) {
            for prop in props.keys() {
                for banned in ["stage", "status", "position", "progress"] {
                    assert!(
                        !prop.contains(banned),
                        "{name}.{prop}: stage and position are derived on the device (AD-8)"
                    );
                }
            }
        }
    }
}

/// QA (round 1): the three checkout codes are members of the closed
/// `ProblemCode` enum (AD-12), so the generated client can decode them.
#[test]
fn ac1_ac2_checkout_problem_codes_are_in_the_closed_enum() {
    let doc = contract();
    let codes: BTreeSet<&str> = schema(&doc, "ProblemCode")["enum"]
        .as_array()
        .expect("enum")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    for code in ["geocode_no_match", "price_changed", "card_declined"] {
        assert!(codes.contains(code), "{code} in ProblemCode");
    }
    assert_eq!(
        schema(&doc, "Problem")["properties"]["code"]["$ref"],
        "#/components/schemas/ProblemCode"
    );
}

/// QA (round 1): every problem example on the story's operations carries the
/// required `Problem` members, a known code and the status it is declared under.
#[test]
fn ac1_ac2_problem_examples_match_their_status_and_schema() {
    let doc = contract();
    let codes: BTreeSet<&str> = schema(&doc, "ProblemCode")["enum"]
        .as_array()
        .expect("enum")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let problem_required = required(schema(&doc, "Problem"));
    let mut seen = 0;
    for (path, method) in [
        ("/me/addresses", "get"),
        ("/me/addresses", "post"),
        ("/me/addresses/{id}", "patch"),
        ("/me/addresses/{id}", "delete"),
        ("/orders", "post"),
        ("/orders", "get"),
        ("/orders/{id}", "get"),
    ] {
        let op = op(&doc, path, method);
        for (status, response) in op["responses"].as_object().expect("responses") {
            let response = resolve(&doc, response);
            let Some(examples) =
                response["content"]["application/problem+json"]["examples"].as_object()
            else {
                continue;
            };
            for (name, example) in examples {
                let value = &example["value"];
                for member in &problem_required {
                    assert!(
                        !value[*member].is_null(),
                        "{method} {path} {status} {name}: {member}"
                    );
                }
                assert_eq!(
                    value["status"].as_i64().map(|s| s.to_string()).as_deref(),
                    Some(status.as_str()),
                    "{method} {path} {name}"
                );
                let code = value["code"].as_str().expect("code");
                assert!(codes.contains(code), "{method} {path} {name}: {code}");
                seen += 1;
            }
        }
    }
    assert!(
        seen >= 4,
        "geocode x2, price_changed, card_declined examples"
    );
}

/// QA (round 1): the 409 example is self-consistent: a known currency,
/// basket-sized quantities and a total equal to the sum of its display lines.
#[test]
fn ac2_price_changed_example_total_is_the_sum_of_its_lines() {
    let doc = contract();
    let post = op(&doc, "/orders", "post");
    let r409 = resolve(&doc, &post["responses"]["409"]);
    let currencies = &schema(&doc, "Currency")["enum"];
    for example in r409["content"]["application/problem+json"]["examples"]
        .as_object()
        .expect("examples")
        .values()
    {
        let change = &example["value"]["price_change"];
        assert!(
            currencies
                .as_array()
                .expect("currencies")
                .contains(&change["currency"]),
            "currency in Currency"
        );
        let mut sum = 0;
        for line in change["lines"].as_array().expect("lines") {
            let q = line["quantity"].as_i64().expect("quantity");
            assert!((1..=10).contains(&q), "quantity {q}");
            assert!(line["unit_price_eur_minor"].as_i64().expect("eur") >= 0);
            sum += q * line["unit_price_display_minor"].as_i64().expect("display");
        }
        assert_eq!(change["total_display_minor"].as_i64(), Some(sum));
    }
}

/// QA (round 1): 201 is a new order and 200 is the replay of a used
/// `Idempotency-Key` (AD-9); the key is a reusable component.
#[test]
fn ac2_create_order_200_is_the_idempotent_replay() {
    let doc = contract();
    let post = op(&doc, "/orders", "post");
    let replay = post["responses"]["200"]["description"]
        .as_str()
        .expect("200 description");
    assert!(replay.contains("Idempotency-Key"), "{replay}");
    assert!(replay.to_lowercase().contains("original order"), "{replay}");
    let desc = post["description"].as_str().expect("description");
    for phrase in ["201", "200", "nothing created"] {
        assert!(desc.contains(phrase), "description mentions {phrase}");
    }
    assert_eq!(
        post["parameters"][0]["$ref"],
        "#/components/parameters/IdempotencyKey"
    );
    // Reads take no idempotency key.
    for (path, method) in [("/orders", "get"), ("/orders/{id}", "get")] {
        let params = op(&doc, path, method)["parameters"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(
            params
                .iter()
                .all(|p| resolve(&doc, p)["name"] != "Idempotency-Key"),
            "{method} {path}"
        );
    }
}

#[test]
fn ac2_ac3_money_and_ids_are_typed() {
    let doc = contract();
    for name in NEW_SCHEMAS {
        let s = schema(&doc, name);
        for (prop, value) in s["properties"].as_object().expect("properties") {
            if prop.ends_with("_minor") {
                assert_int64(value, &format!("{name}.{prop}"));
            }
            // `play_card_id` is the `PlayCardId` enum, not a uuid.
            if (prop == "id" || prop.ends_with("_id")) && prop != "play_card_id" {
                assert_uuid(value, &format!("{name}.{prop}"));
            }
            if prop.ends_with("_at") {
                assert_eq!(value["format"], "date-time", "{name}.{prop}");
            }
        }
    }
}
