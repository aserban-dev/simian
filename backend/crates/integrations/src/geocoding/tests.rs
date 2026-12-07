//! Story 5-3 (FR-33.AC-2, AC-3): `GoogleGeocoder` through the shared `OutboundClient`
//! with a scripted transport, so the register, the switch, the pinned host and the
//! response mapping run without network (T-3, T-5).

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use serde_json::{Value, json};
use simian_domain::flags::Flags;
use simian_domain::systems::{
    BlockReason, BoxFuture, StateError, System, SystemState, SystemStatus,
};

use super::*;
use crate::http::register::Row;
use crate::http::{HeaderMap, Response, TransportError};

#[derive(Default)]
struct ScriptedTransport {
    script: Mutex<VecDeque<Response>>,
    urls: Mutex<Vec<String>>,
}

impl Transport for ScriptedTransport {
    async fn send(&self, req: &OutboundRequest) -> Result<Response, TransportError> {
        self.urls.lock().unwrap().push(req.url.clone());
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .ok_or(TransportError::Timeout)
    }
}

/// A system state with an optional block and no holds.
struct State(Option<BlockReason>);

impl SystemState for State {
    fn status(&self, _: System) -> BoxFuture<'_, Result<SystemStatus, StateError>> {
        let blocked = self.0;
        Box::pin(async move {
            Ok(SystemStatus {
                blocked,
                hold_remaining: None,
            })
        })
    }
    fn hold(&self, _: System, w: Duration, _: bool) -> BoxFuture<'_, Result<Duration, StateError>> {
        Box::pin(async move { Ok(w) })
    }
    fn record_throttle_event(&self, _: System) -> BoxFuture<'_, Result<u32, StateError>> {
        Box::pin(async { Ok(1) })
    }
    fn block(&self, _: System, _: BlockReason) -> BoxFuture<'_, Result<(), StateError>> {
        Box::pin(async { Ok(()) })
    }
}

fn rows(status: &str) -> Vec<Row> {
    vec![Row {
        system: "geocoding".into(),
        domain: "maps.googleapis.com".into(),
        status: status.into(),
    }]
}

fn ok(body: Value) -> Response {
    Response {
        status: 200,
        headers: HeaderMap::new(),
        body: body.to_string().into_bytes(),
    }
}

fn geocoder(
    rows: Vec<Row>,
    flags: Flags,
    blocked: Option<BlockReason>,
    script: Vec<Response>,
) -> (
    GoogleGeocoder<ScriptedTransport>,
    Arc<OutboundClient<ScriptedTransport>>,
) {
    let client = Arc::new(OutboundClient::with_parts(
        rows,
        ScriptedTransport {
            script: Mutex::new(script.into()),
            urls: Mutex::default(),
        },
        Arc::new(flags),
        Arc::new(State(blocked)),
        Arc::new(|| 0.0),
        Arc::new(|| SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000)),
    ));
    let key = ApiKey::new(" test-key ").unwrap();
    (GoogleGeocoder::new(client.clone(), key), client)
}

fn query() -> GeocodeQuery {
    GeocodeQuery {
        street: "Calle Mayor 1".into(),
        city: "Madrid".into(),
        postcode: "28013".into(),
        country: "ES".into(),
    }
}

fn found(lat: f64, lng: f64) -> Value {
    json!({"status": "OK", "results": [
        {"geometry": {"location": {"lat": lat, "lng": lng}}},
        {"geometry": {"location": {"lat": 1.0, "lng": 1.0}}}
    ]})
}

#[test]
fn story_5_3_api_key_is_trimmed_blank_none_and_redacted() {
    assert!(ApiKey::new("  ").is_none());
    let key = ApiKey::new(" abc ").unwrap();
    assert_eq!(key, ApiKey("abc".into()));
    assert_eq!(format!("{key:?}"), "ApiKey(<redacted>)");
}

#[test]
fn story_5_3_request_url_is_form_urlencoded_with_country_component() {
    let url = request_url(&query(), &ApiKey::new("k&y").unwrap());
    assert_eq!(
        url,
        "https://maps.googleapis.com/maps/api/geocode/json?address=Calle+Mayor+1%2C+28013+Madrid&components=country%3AES&key=k%26y"
    );
}

#[tokio::test(start_paused = true)]
async fn story_5_3_ac2_ok_returns_first_location_with_one_call() {
    let (g, c) = geocoder(
        rows("Approved 2026-12-06"),
        Flags::default(),
        None,
        vec![ok(found(40.4168, -3.7038))],
    );
    let p = g.geocode(&query()).await.unwrap();
    assert_eq!((p.lat(), p.lng()), (40.4168, -3.7038));
    let urls = c.transport().urls.lock().unwrap().clone();
    assert_eq!(urls.len(), 1);
    assert!(urls[0].starts_with(GEOCODE_URL));
}

#[tokio::test(start_paused = true)]
async fn story_5_3_ac3_zero_results_is_no_match() {
    let (g, _) = geocoder(
        rows("Approved"),
        Flags::default(),
        None,
        vec![ok(json!({"status": "ZERO_RESULTS", "results": []}))],
    );
    assert_eq!(g.geocode(&query()).await, Err(GeocodeError::NoMatch));
}

#[tokio::test(start_paused = true)]
async fn story_5_3_ac3_bad_or_error_responses_are_unavailable() {
    let cases = [
        (
            ok(json!({"status": "REQUEST_DENIED", "results": []})),
            "geocode_status_error",
        ),
        (
            ok(json!({"status": "OK", "results": []})),
            "geocode_bad_response",
        ),
        (ok(found(91.0, 0.0)), "geocode_bad_response"),
        (ok(json!({"results": []})), "geocode_bad_response"),
        (
            Response {
                status: 200,
                headers: HeaderMap::new(),
                body: b"not json".to_vec(),
            },
            "geocode_bad_response",
        ),
        (
            Response {
                status: 404,
                headers: HeaderMap::new(),
                body: Vec::new(),
            },
            "geocode_http_status",
        ),
    ];
    for (resp, code) in cases {
        let (g, _) = geocoder(rows("Approved"), Flags::default(), None, vec![resp]);
        assert_eq!(
            g.geocode(&query()).await,
            Err(GeocodeError::Unavailable(code))
        );
    }
}

#[tokio::test(start_paused = true)]
async fn story_5_3_ac3_refusals_are_unavailable_without_io() {
    let (off, _) =
        Flags::from_rows([("systems.geocoding.enabled".to_string(), Value::Bool(false))]);
    let cases = [
        (
            rows("Proposed"),
            Flags::default(),
            None,
            "outbound_not_approved",
        ),
        (rows("Approved"), off, None, "outbound_switched_off"),
        (
            rows("Approved"),
            Flags::default(),
            Some(BlockReason::Http403),
            "outbound_blocked",
        ),
    ];
    for (rows, flags, blocked, code) in cases {
        let (g, c) = geocoder(rows, flags, blocked, vec![ok(found(1.0, 1.0))]);
        assert_eq!(
            g.geocode(&query()).await,
            Err(GeocodeError::Unavailable(code))
        );
        assert!(c.transport().urls.lock().unwrap().is_empty(), "{code}");
    }
}

#[tokio::test(start_paused = true)]
async fn story_5_3_ac3_timeouts_are_unavailable() {
    let (g, _) = geocoder(rows("Approved"), Flags::default(), None, vec![]);
    assert_eq!(
        g.geocode(&query()).await,
        Err(GeocodeError::Unavailable("outbound_timeout"))
    );
}
