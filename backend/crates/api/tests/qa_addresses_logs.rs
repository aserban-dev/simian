//! Story 5-3 QA (C-9, T-1): address failures log `address_geocode_failed` and
//! `address_store_failed` with an error code only, never the address text, token or
//! UID. Alone in its binary so no parallel test caches these callsites as disabled
//! (T-5). No database needed.

mod support;

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::StatusCode;
use serde_json::json;
use simian_api::telemetry::json_layer;
use simian_domain::address::{GeoPoint, GeocodeError, GeocodeFuture, GeocodeQuery, Geocoder};
use support::auth::*;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Answers each call from a fixed list, in order.
struct Scripted(Mutex<Vec<Result<GeoPoint, GeocodeError>>>);

impl Geocoder for Scripted {
    fn geocode<'a>(&'a self, _query: &'a GeocodeQuery) -> GeocodeFuture<'a> {
        Box::pin(async move { self.0.lock().unwrap().remove(0) })
    }
}

#[tokio::test]
async fn story_5_3_ac3_failures_log_codes_never_address_text() {
    let captured = Captured::default();
    let sink = captured.clone();
    let _guard = tracing_subscriber::registry()
        .with(json_layer(move || sink.clone()))
        .set_default();

    let uid = "uid-secret-5-3";
    let street = "Calle Secreta 77";
    let city = "Villaoculta";
    let body = json!({"name": "Casa Privada", "street": street, "city": city, "postcode": "99999", "country": "ES"})
        .to_string();
    let accounts = Arc::new(MemoryAccounts::default());
    let mut state = state(dead_pool(), auth(source(), accounts));
    state.db_timeout = Duration::from_millis(200);
    let bearer = token(uid);

    // No geocoder configured.
    let r = call_bearer(&state, "POST", "/me/addresses", &bearer, Some(&body)).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    // Geocoder unavailable, then a match whose save hits a dead store.
    state.geocoder = Some(Arc::new(Scripted(Mutex::new(vec![
        Err(GeocodeError::Unavailable("outbound_timeout")),
        Ok(GeoPoint::new(1.0, 2.0).unwrap()),
    ]))));
    let r = call_bearer(&state, "POST", "/me/addresses", &bearer, Some(&body)).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    let r = call_bearer(&state, "POST", "/me/addresses", &bearer, Some(&body)).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);

    let text = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    for needle in [
        "address_geocode_failed",
        "geocoding_not_configured",
        "outbound_timeout",
        "address_store_failed",
    ] {
        assert!(text.contains(needle), "{needle} logged: {text}");
    }
    for secret in [uid, street, city, "Casa Privada", "99999", bearer.as_str()] {
        assert!(!text.contains(secret), "log leaks {secret}: {text}");
    }
}
