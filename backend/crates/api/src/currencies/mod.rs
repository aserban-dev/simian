//! Public `GET /currencies` (story 3-3, ADR 0030): the display-currency rates.
//! Rates come only from a [`RateSource`]; a live source replaces [`FixedRates`]
//! here without changing the contract or the body builder (FR-31.AC-3).

use axum::Json;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use simian_domain::currency::{FixedRates, RateSource};

/// The phase-1 rate source served by the API.
pub fn rate_source() -> &'static dyn RateSource {
    &FixedRates
}

/// `CurrencyList` body: one `CurrencyRate` per display currency, in `RateSource::rates` order.
pub fn currency_list(source: &dyn RateSource) -> Value {
    let items: Vec<Value> = source
        .rates()
        .into_iter()
        .map(|r| {
            json!({
                "code": r.currency.code(),
                "rate_ppm": r.rate_ppm,
                "minor_digits": r.minor_digits,
            })
        })
        .collect();
    json!({ "items": items })
}

/// `GET /currencies`: public and DB-free.
pub async fn list_currencies() -> Response {
    Json(currency_list(rate_source())).into_response()
}
