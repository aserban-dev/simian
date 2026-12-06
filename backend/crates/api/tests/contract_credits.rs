//! Story 10-1 AC-1: public `GET /credits` in `backend/openapi/simian.yaml`
//! returns sources with licence and creators with source-page links,
//! cursor-paginated.

use serde_json::Value;

fn contract() -> Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../openapi/simian.yaml"
    ))
    .expect("contract file");
    serde_yaml_ng::from_str(&text).expect("valid yaml")
}

fn required(schema: &Value) -> Vec<&str> {
    schema["required"]
        .as_array()
        .expect("required list")
        .iter()
        .filter_map(Value::as_str)
        .collect()
}

#[test]
fn ac1_credits_is_public_with_optional_cursor_and_credit_page() {
    let doc = contract();
    let op = &doc["paths"]["/credits"]["get"];
    assert_eq!(op["security"], Value::Array(vec![]), "public (FR-8.AC-4)");
    let params = op["parameters"].as_array().expect("parameters");
    assert_eq!(params.len(), 1, "only cursor; no lang");
    let cursor = &params[0];
    assert_eq!(cursor["name"], "cursor");
    assert_eq!(cursor["in"], "query");
    assert_eq!(cursor["required"], false);
    assert_eq!(cursor["schema"]["type"], "string");
    assert_eq!(
        op["responses"]["200"]["content"]["application/json"]["schema"]["$ref"],
        "#/components/schemas/CreditPage"
    );
    for code in ["400", "429", "500", "503"] {
        assert!(op["responses"][code]["$ref"].is_string(), "{code} declared");
    }
}

#[test]
fn ac1_credit_page_has_sources_creators_links_and_next_cursor() {
    let doc = contract();
    let schemas = &doc["components"]["schemas"];
    let page = &schemas["CreditPage"];
    assert_eq!(required(page), ["sources", "items", "next_cursor"]);
    assert_eq!(page["properties"]["next_cursor"]["nullable"], true);
    assert_eq!(
        page["properties"]["sources"]["items"]["$ref"],
        "#/components/schemas/CreditSource"
    );
    assert_eq!(
        page["properties"]["items"]["items"]["$ref"],
        "#/components/schemas/CreditItem"
    );
    assert_eq!(required(&schemas["CreditSource"]), ["source", "license"]);
    let item = &schemas["CreditItem"];
    assert_eq!(
        required(item),
        ["source", "license", "creator_name", "source_url"]
    );
    assert_eq!(item["properties"]["creator_name"]["nullable"], true, "C-7");
    assert!(item["properties"]["source_url"]["nullable"].is_null());
}

#[test]
fn ac1_credits_is_list_credits_served_by_story_10_2() {
    let op = &contract()["paths"]["/credits"]["get"];
    assert_eq!(op["operationId"], "listCredits");
    assert!(op["x-simian-pending"].is_null(), "served by story 10-2");
    let path = &contract()["paths"]["/credits"];
    let methods: Vec<&String> = path.as_object().expect("path item").keys().collect();
    assert_eq!(methods, ["get"], "read-only endpoint");
}

#[test]
fn ac1_credits_errors_reuse_shared_problem_responses() {
    let doc = contract();
    let responses = &doc["paths"]["/credits"]["get"]["responses"];
    for (code, name) in [
        ("400", "ValidationFailed"),
        ("429", "RateLimited"),
        ("500", "Internal"),
        ("503", "Unavailable"),
    ] {
        assert_eq!(
            responses[code]["$ref"],
            format!("#/components/responses/{name}"),
            "{code} (AD-12)"
        );
        assert!(
            doc["components"]["responses"][name].is_object(),
            "{name} defined"
        );
    }
    let codes: Vec<&String> = responses.as_object().expect("responses").keys().collect();
    assert_eq!(codes, ["200", "400", "429", "500", "503"], "no 401: public");
}

#[test]
fn ac1_credit_fields_are_snake_case_strings() {
    let doc = contract();
    let schemas = &doc["components"]["schemas"];
    for (schema, fields) in [
        ("CreditSource", &["source", "license"][..]),
        (
            "CreditItem",
            &["source", "license", "creator_name", "source_url"][..],
        ),
    ] {
        let props = schemas[schema]["properties"].as_object().expect("props");
        let mut names: Vec<&str> = props.keys().map(String::as_str).collect();
        names.sort_unstable();
        let mut expected = fields.to_vec();
        expected.sort_unstable();
        assert_eq!(names, expected, "{schema} has exactly these fields");
        for field in fields {
            assert_eq!(props[*field]["type"], "string", "{schema}.{field}");
        }
    }
    assert_eq!(
        schemas["CreditPage"]["properties"]["sources"]["type"],
        "array"
    );
    assert_eq!(
        schemas["CreditPage"]["properties"]["items"]["type"],
        "array"
    );
    assert_eq!(
        schemas["CreditPage"]["properties"]["next_cursor"]["type"],
        "string"
    );
}
