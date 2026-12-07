//! Story 3-3 AC-3: `GET /currencies` serves the `RateSource` rates as `CurrencyList`,
//! with no database.

use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use simian_api::currencies::currency_list;
use simian_api::{AppState, ROUTES, app};
use simian_domain::currency::{Currency, Rate, RateSource};
use tower::ServiceExt;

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

fn contract() -> Value {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../openapi/simian.yaml"
    ))
    .expect("contract file");
    serde_yaml_ng::from_str(&text).expect("valid yaml")
}

async fn get_currencies() -> (StatusCode, String, Value) {
    let response = app(state())
        .oneshot(Request::get("/currencies").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        content_type,
        serde_json::from_slice(&bytes).expect("json body"),
    )
}

#[tokio::test]
async fn ac3_get_currencies_returns_the_phase_one_rates_in_order() {
    let (status, content_type, body) = get_currencies().await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "application/json");
    assert_eq!(
        body,
        json!({"items": [
            {"code": "EUR", "rate_ppm": 1_000_000, "minor_digits": 2},
            {"code": "USD", "rate_ppm": 1_100_000, "minor_digits": 2},
            {"code": "GBP", "rate_ppm": 850_000, "minor_digits": 2},
        ]})
    );
}

#[tokio::test]
async fn ac3_body_matches_the_currency_list_schema() {
    let (_, _, body) = get_currencies().await;
    let doc = contract();
    let schemas = &doc["components"]["schemas"];
    let list = body.as_object().expect("object");
    let list_props: Vec<_> = schemas["CurrencyList"]["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(list.keys().collect::<Vec<_>>(), list_props);
    let rate = &schemas["CurrencyRate"];
    let mut fields: Vec<&str> = rate["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    fields.sort_unstable();
    let codes = schemas["Currency"]["enum"]
        .as_array()
        .expect("Currency enum");
    let digits = &rate["properties"]["minor_digits"];
    for item in body["items"].as_array().expect("items") {
        let mut keys: Vec<&str> = item
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, fields, "{item}");
        assert!(codes.contains(&item["code"]), "{item}");
        assert!(item["rate_ppm"].as_i64().is_some_and(|r| r >= 1), "{item}");
        let d = item["minor_digits"].as_i64().expect("integer");
        assert!(
            d >= digits["minimum"].as_i64().unwrap() && d <= digits["maximum"].as_i64().unwrap()
        );
    }
}

#[test]
fn ac3_route_is_served_and_operation_is_not_pending() {
    assert!(
        ROUTES
            .iter()
            .any(|r| r.method == "GET" && r.path == "/currencies")
    );
    let op = &contract()["paths"]["/currencies"]["get"];
    assert!(op.get("x-simian-pending").is_none());
    assert_eq!(op["security"], json!([]));
}

struct LiveRates;

impl RateSource for LiveRates {
    fn rate(&self, currency: Currency) -> Rate {
        Rate {
            currency,
            rate_ppm: 1_234_567,
            minor_digits: 2,
        }
    }
}

#[test]
fn ac3_body_comes_from_any_rate_source() {
    let body = currency_list(&LiveRates);
    let rates: Vec<_> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| (i["code"].as_str().unwrap(), i["rate_ppm"].as_i64().unwrap()))
        .collect();
    assert_eq!(
        rates,
        [("EUR", 1_234_567), ("USD", 1_234_567), ("GBP", 1_234_567)]
    );
}
