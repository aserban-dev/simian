//! Story 3-1 AC-1..AC-3: search, filter and sort parameters on `GET /products`,
//! the public `GET /currencies`, and the shared AD-4 conversion vectors.

use serde_json::{Value, json};

fn read(file: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../openapi/{file}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .expect("file")
}

fn contract() -> Value {
    serde_yaml_ng::from_str(&read("simian.yaml")).expect("valid yaml")
}

fn vectors() -> Value {
    serde_json::from_str(&read("currency-vectors.json")).expect("valid json")
}

fn resolve<'a>(doc: &'a Value, node: &'a Value) -> &'a Value {
    let mut node = node;
    while let Some(reference) = node.get("$ref").and_then(Value::as_str) {
        node = doc.pointer(&reference[1..]).expect("dangling $ref");
    }
    node
}

fn param<'a>(doc: &'a Value, name: &str) -> &'a Value {
    doc["paths"]["/products"]["get"]["parameters"]
        .as_array()
        .expect("parameters")
        .iter()
        .map(|p| resolve(doc, p))
        .find(|p| p["name"] == name)
        .unwrap_or_else(|| panic!("GET /products has no `{name}`"))
}

#[test]
fn ac1_products_take_optional_search_filter_and_sort_parameters() {
    let doc = contract();
    for name in [
        "q",
        "category",
        "min_price_minor",
        "max_price_minor",
        "currency",
        "min_rating",
        "sort",
    ] {
        let p = param(&doc, name);
        assert_eq!(p["in"], "query", "{name}");
        assert_ne!(p["required"], true, "{name} is optional");
    }
    for name in ["min_price_minor", "max_price_minor"] {
        let s = &param(&doc, name)["schema"];
        assert_eq!(s["type"], "integer", "{name}");
        assert_eq!(s["format"], "int64", "{name}");
        assert_eq!(s["minimum"], 0, "{name}");
    }
    let q = &param(&doc, "q")["schema"];
    assert_eq!(q["type"], "string");
    assert_eq!(q["minLength"], 1, "an empty query is invalid, not a browse");
    let rating = &param(&doc, "min_rating")["schema"];
    assert_eq!(rating["minimum"], 1);
    assert_eq!(rating["maximum"], 5);
    let sort = resolve(&doc, &param(&doc, "sort")["schema"]);
    assert_eq!(
        sort["enum"],
        json!(["price_asc", "price_desc", "rating", "newest"])
    );
    assert_eq!(sort["default"], "newest");
    let currency = resolve(&doc, &param(&doc, "currency")["schema"]);
    assert_eq!(currency["enum"], json!(["EUR", "USD", "GBP"]));
    assert!(
        doc["paths"]["/products"]["get"]["responses"]["400"].is_object(),
        "400 validation_failed is contracted"
    );
    // Story 1-4 serves /products, so it carries no pending marker
    // (contract_routes fails a routed operation that keeps one); the new
    // parameters are implemented by story 3-2-search-api.
    assert!(
        doc["paths"]["/products"]["get"]["x-simian-pending"].is_null(),
        "/products is served since story 1-4"
    );
}

#[test]
fn ac1_price_bounds_say_they_need_a_currency() {
    let doc = contract();
    let text = |name: &str| {
        param(&doc, name)["description"]
            .as_str()
            .expect("description")
            .to_owned()
    };
    for name in ["min_price_minor", "max_price_minor"] {
        assert!(
            text(name).contains("Requires `currency`"),
            "{name} documents that a bound needs a currency"
        );
    }
    assert!(
        text("max_price_minor").contains("400 validation_failed with field max_price_minor"),
        "min > max is a 400 on max_price_minor"
    );
    assert!(
        text("currency").contains("Required when a price bound is given"),
        "currency is required with a bound"
    );
    assert!(
        text("currency").contains("400 validation_failed with field currency"),
        "a bound without currency is a 400 on currency"
    );
}

#[test]
fn ac2_currencies_is_public_served_and_returns_currency_list() {
    let doc = contract();
    let op = &doc["paths"]["/currencies"]["get"];
    assert_eq!(op["security"], json!([]));
    // Served since story 3-3, so the pending marker is gone.
    assert!(op.get("x-simian-pending").is_none());
    assert_eq!(
        op["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/CurrencyList"
    );
    for code in ["429", "500", "503"] {
        assert!(op["responses"][code].is_object(), "{code}");
    }
    let schemas = &doc["components"]["schemas"];
    let item = &schemas["CurrencyList"]["properties"]["items"]["items"]["$ref"];
    assert_eq!(item, "#/components/schemas/CurrencyRate");
    let currency = &schemas["CurrencyRate"];
    assert_eq!(
        currency["required"],
        json!(["code", "rate_ppm", "minor_digits"])
    );
    assert_eq!(currency["properties"]["rate_ppm"]["type"], "integer");
    assert_eq!(currency["properties"]["rate_ppm"]["format"], "int64");
    assert_eq!(currency["properties"]["minor_digits"]["format"], "int32");
    assert_eq!(
        currency["properties"]["code"]["$ref"],
        "#/components/schemas/Currency"
    );
}

/// Reference integer implementation of AD-4 (ADR 0030).
fn convert(eur_minor: i128, rate_ppm: i128) -> i128 {
    let n = eur_minor * rate_ppm;
    let (q, r) = (n / 1_000_000, n % 1_000_000);
    if r.abs() * 2 >= 1_000_000 {
        q + n.signum()
    } else {
        q
    }
}

fn int(v: &Value, key: &str) -> i128 {
    v[key]
        .as_i64()
        .unwrap_or_else(|| panic!("{key} in {v}"))
        .into()
}

#[test]
fn ac3_every_vector_matches_the_reference_implementation() {
    let v = vectors();
    let mut count = 0;
    for c in v["unit"].as_array().expect("unit") {
        assert!(
            int(c, "eur_minor") * int(c, "rate_ppm") <= i128::from(i64::MAX),
            "the product fits i64, so Rust i64 and Dart int agree: {c}"
        );
        assert_eq!(
            convert(int(c, "eur_minor"), int(c, "rate_ppm")),
            int(c, "expected"),
            "{c}"
        );
        count += 1;
    }
    for c in v["line"].as_array().expect("line") {
        let line = convert(int(c, "eur_minor"), int(c, "rate_ppm")) * int(c, "quantity");
        assert_eq!(line, int(c, "expected"), "{c}");
        count += 1;
    }
    for c in v["total"].as_array().expect("total") {
        let rate = int(c, "rate_ppm");
        let total: i128 = c["lines"]
            .as_array()
            .expect("lines")
            .iter()
            .map(|l| convert(int(l, "eur_minor"), rate) * int(l, "quantity"))
            .sum();
        assert_eq!(total, int(c, "expected"), "{c}");
        count += 1;
    }
    for c in v["filter_bounds"].as_array().expect("filter_bounds") {
        let rate = int(c, "rate_ppm");
        let lo = int(c, "min_minor") * 1_000_000 / rate;
        let hi = (int(c, "max_minor") * 1_000_000 + rate - 1) / rate;
        assert_eq!(lo, int(c, "eur_min"), "{c}");
        assert_eq!(hi, int(c, "eur_max"), "{c}");
        count += 1;
    }
    assert!(count >= 20, "vectors present: {count}");
}

#[test]
fn ac3_vectors_cover_the_half_case_and_carry_their_own_rates() {
    let v = vectors();
    let half = v["unit"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["eur_minor"] == 5 && c["rate_ppm"] == 1_100_000)
        .expect("5 at 1.1 vector");
    assert_eq!(half["expected"], 6);
    for section in ["unit", "line", "total", "filter_bounds"] {
        for c in v[section].as_array().expect(section) {
            assert!(
                c["rate_ppm"].is_i64(),
                "{section} vector without rate_ppm: {c}"
            );
        }
    }
}

#[test]
fn ac1_category_is_an_optional_uuid_and_enums_are_named_schemas() {
    let doc = contract();
    assert_ne!(
        param(&doc, "category")["required"],
        true,
        "search needs no category"
    );
    let category = &param(&doc, "category")["schema"];
    assert_eq!(category["type"], "string");
    assert_eq!(category["format"], "uuid");
    // Named components make the generated clients share one enum type.
    assert_eq!(
        param(&doc, "sort")["schema"]["$ref"],
        "#/components/schemas/ProductSort"
    );
    assert_eq!(
        param(&doc, "currency")["schema"]["$ref"],
        "#/components/schemas/Currency"
    );
    let rating = &param(&doc, "min_rating")["schema"];
    assert_eq!(rating["type"], "integer");
}

#[test]
fn ac2_currency_codes_are_exactly_eur_usd_gbp_with_bounded_digits() {
    let doc = contract();
    let schemas = &doc["components"]["schemas"];
    assert_eq!(schemas["Currency"]["enum"], json!(["EUR", "USD", "GBP"]));
    let props = &schemas["CurrencyRate"]["properties"];
    assert_eq!(props["rate_ppm"]["minimum"], 1, "a rate is never zero");
    assert_eq!(props["minor_digits"]["type"], "integer");
    assert_eq!(props["minor_digits"]["minimum"], 0);
    assert_eq!(props["minor_digits"]["maximum"], 3);
    assert_eq!(schemas["CurrencyList"]["required"], json!(["items"]));
    assert!(
        doc["paths"]["/currencies"]["get"]["parameters"].is_null(),
        "GET /currencies takes no parameters"
    );
}

#[test]
fn ac3_filter_bound_vectors_widen_and_vector_names_are_unique() {
    let v = vectors();
    assert_eq!(v["version"], 1);
    for c in v["filter_bounds"].as_array().expect("filter_bounds") {
        let rate = int(c, "rate_ppm");
        // Converting the EUR bounds back must not narrow the display range.
        assert!(
            int(c, "eur_min") * rate <= int(c, "min_minor") * 1_000_000,
            "{c}"
        );
        assert!(
            int(c, "eur_max") * rate >= int(c, "max_minor") * 1_000_000,
            "{c}"
        );
        assert!(rate > 500_000, "vectors stay in the documented range: {c}");
    }
    let mut names = std::collections::HashSet::new();
    for section in ["unit", "line", "total", "filter_bounds"] {
        for c in v[section].as_array().expect(section) {
            let name = c["name"].as_str().expect("every vector is named");
            assert!(
                names.insert(format!("{section}/{name}")),
                "duplicate {name}"
            );
        }
    }
}

fn client(file: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/../../../mobile/packages/simian_api/{file}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("{file}: {e}"))
}

#[test]
fn ac3_generated_client_has_the_new_operation_parameters_and_enums() {
    let doc = contract();
    let api = client("lib/src/api/default_api.dart");
    assert!(
        api.contains("listCurrencies("),
        "client lacks listCurrencies"
    );
    for name in [
        "q",
        "category",
        "min_price_minor",
        "max_price_minor",
        "currency",
        "min_rating",
        "sort",
    ] {
        assert!(
            api.contains(&format!("r'{name}':")),
            "client does not send `{name}`"
        );
    }
    for (schema, file) in [
        ("ProductSort", "lib/src/model/product_sort.dart"),
        ("Currency", "lib/src/model/currency.dart"),
    ] {
        let dart = client(file);
        for value in doc["components"]["schemas"][schema]["enum"]
            .as_array()
            .expect("enum")
        {
            let wire = format!("wireName: r'{}'", value.as_str().unwrap());
            assert!(dart.contains(&wire), "{schema} client lacks {wire}");
        }
    }
    let currency = client("lib/src/model/currency_rate.dart");
    for key in ["r'rate_ppm'", "r'minor_digits'", "r'code'"] {
        assert!(currency.contains(key), "CurrencyRate client lacks {key}");
    }
    let files = client(".openapi-generator/FILES");
    for f in [
        "lib/src/model/currency.dart",
        "lib/src/model/currency_list.dart",
        "lib/src/model/currency_rate.dart",
        "lib/src/model/product_sort.dart",
    ] {
        assert!(files.contains(f), "{f} not generated");
    }
}
