//! Google Geocoding adapter (story 5-3, FR-33.AC-2) behind the domain
//! [`Geocoder`] port. Every call goes through [`OutboundClient`] as
//! `System::Geocoding`; the client never logs URLs, so the key in the query string stays
//! out of logs (C-9). Nothing here logs.

use std::fmt;
use std::sync::Arc;

use serde_json::Value;
use simian_domain::address::{GeoPoint, GeocodeError, GeocodeFuture, GeocodeQuery, Geocoder};
use simian_domain::systems::System;

use crate::http::{OutboundClient, OutboundRequest, Transport};

#[cfg(test)]
mod tests;

/// The Geocoding web service (JSON output).
pub const GEOCODE_URL: &str = "https://maps.googleapis.com/maps/api/geocode/json";

/// The server API key (`SIMIAN_GEOCODING_API_KEY`, C-4). Never printed.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiKey(String);

impl ApiKey {
    /// Trims `value`; blank is `None`.
    pub fn new(value: &str) -> Option<ApiKey> {
        let v = value.trim();
        (!v.is_empty()).then(|| ApiKey(v.to_owned()))
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiKey(<redacted>)")
    }
}

/// Builds the request URL for `query`: `address`, a `components=country:CC` filter and
/// the key, form-urlencoded.
pub fn request_url(query: &GeocodeQuery, key: &ApiKey) -> String {
    let params = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("address", &query.line())
        .append_pair("components", &format!("country:{}", query.country))
        .append_pair("key", &key.0)
        .finish();
    format!("{GEOCODE_URL}?{params}")
}

/// Maps a Geocoding response body: `OK` → the first result's location, `ZERO_RESULTS`
/// → [`GeocodeError::NoMatch`], anything else → unavailable.
pub fn parse_response(body: &[u8]) -> Result<GeoPoint, GeocodeError> {
    let bad = GeocodeError::Unavailable("geocode_bad_response");
    let doc: Value = serde_json::from_slice(body).map_err(|_| bad)?;
    match doc.get("status").and_then(Value::as_str) {
        Some("OK") => {
            let location = doc
                .get("results")
                .and_then(Value::as_array)
                .and_then(|r| r.first())
                .and_then(|r| r.pointer("/geometry/location"))
                .ok_or(bad)?;
            let lat = location.get("lat").and_then(Value::as_f64).ok_or(bad)?;
            let lng = location.get("lng").and_then(Value::as_f64).ok_or(bad)?;
            GeoPoint::new(lat, lng).ok_or(bad)
        }
        Some("ZERO_RESULTS") => Err(GeocodeError::NoMatch),
        Some(_) => Err(GeocodeError::Unavailable("geocode_status_error")),
        None => Err(bad),
    }
}

/// Geocodes through Google with the shared outbound client.
pub struct GoogleGeocoder<T: Transport + 'static> {
    client: Arc<OutboundClient<T>>,
    key: ApiKey,
}

impl<T: Transport + 'static> GoogleGeocoder<T> {
    pub fn new(client: Arc<OutboundClient<T>>, key: ApiKey) -> Self {
        GoogleGeocoder { client, key }
    }
}

impl<T: Transport + 'static> Geocoder for GoogleGeocoder<T> {
    fn geocode<'a>(&'a self, query: &'a GeocodeQuery) -> GeocodeFuture<'a> {
        Box::pin(async move {
            let req =
                OutboundRequest::get(System::Geocoding, request_url(query, &self.key)).idempotent();
            let resp = self
                .client
                .send(req)
                .await
                .map_err(|e| GeocodeError::Unavailable(e.code()))?;
            if resp.status != 200 {
                return Err(GeocodeError::Unavailable("geocode_http_status"));
            }
            parse_response(&resp.body)
        })
    }
}
