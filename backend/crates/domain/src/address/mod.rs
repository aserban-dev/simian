//! Delivery addresses (story 5-3, FR-33, AD-10): field rules, the geocoding port and
//! its errors. An address is geocoded once per save (create, or an edit of an address
//! field), never on a read.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

/// Longest accepted text field, in characters.
pub const MAX_FIELD_CHARS: usize = 200;

/// The four fields whose change re-geocodes an address.
pub const ADDRESS_FIELDS: [&str; 4] = ["street", "city", "postcode", "country"];

/// WGS 84 coordinates in degrees; only constructible in range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoPoint {
    lat: f64,
    lng: f64,
}

impl GeoPoint {
    /// `None` unless `lat` is in -90..=90 and `lng` in -180..=180 (both finite).
    pub fn new(lat: f64, lng: f64) -> Option<GeoPoint> {
        ((-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lng))
            .then_some(GeoPoint { lat, lng })
    }

    pub fn lat(self) -> f64 {
        self.lat
    }

    pub fn lng(self) -> f64 {
        self.lng
    }
}

/// The text a geocoder resolves; never logged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeocodeQuery {
    pub street: String,
    pub city: String,
    pub postcode: String,
    /// ISO 3166-1 alpha-2.
    pub country: String,
}

impl GeocodeQuery {
    /// One line, `street, postcode city`; the country goes in a component filter.
    pub fn line(&self) -> String {
        format!("{}, {} {}", self.street, self.postcode, self.city)
    }
}

/// Why geocoding gave no location. Carries no address text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GeocodeError {
    /// The geocoder answered and found nothing.
    #[error("no geocoding match")]
    NoMatch,
    /// The geocoder could not answer; the code is the stable reason (C-B6).
    #[error("geocoder unavailable")]
    Unavailable(&'static str),
}

impl GeocodeError {
    pub fn code(self) -> &'static str {
        match self {
            GeocodeError::NoMatch => "geocode_no_match",
            GeocodeError::Unavailable(code) => code,
        }
    }
}

pub type GeocodeFuture<'a> =
    Pin<Box<dyn Future<Output = Result<GeoPoint, GeocodeError>> + Send + 'a>>;

/// Geocoding port; the adapter is `simian_integrations::geocoding`.
pub trait Geocoder: Send + Sync {
    fn geocode<'a>(&'a self, query: &'a GeocodeQuery) -> GeocodeFuture<'a>;
}

/// A validated new address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAddress {
    pub name: String,
    pub query: GeocodeQuery,
    pub is_default: bool,
}

/// A validated change; `None` keeps the stored value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AddressPatch {
    pub name: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub postcode: Option<String>,
    pub country: Option<String>,
    pub is_default: Option<bool>,
}

impl AddressPatch {
    /// True when the patch changes an address field, so it must be geocoded.
    pub fn needs_geocode(&self) -> bool {
        self.street.is_some()
            || self.city.is_some()
            || self.postcode.is_some()
            || self.country.is_some()
    }

    /// The stored text with this patch applied.
    pub fn merge(&self, stored: &GeocodeQuery) -> GeocodeQuery {
        let pick = |new: &Option<String>, old: &String| new.clone().unwrap_or_else(|| old.clone());
        GeocodeQuery {
            street: pick(&self.street, &stored.street),
            city: pick(&self.city, &stored.city),
            postcode: pick(&self.postcode, &stored.postcode),
            country: pick(&self.country, &stored.country),
        }
    }
}

/// Field name → reason, for a 400 `validation_failed`.
pub type FieldErrors = BTreeMap<String, &'static str>;

/// A JSON value as the validators see it, so the domain needs no HTTP types.
pub type Body = serde_json::Map<String, serde_json::Value>;

fn text(field: &str, value: &serde_json::Value, errors: &mut FieldErrors) -> Option<String> {
    let Some(s) = value.as_str() else {
        errors.insert(field.to_owned(), "must be a string");
        return None;
    };
    if s.trim().is_empty() {
        errors.insert(field.to_owned(), "must not be blank");
        return None;
    }
    if s.contains('\0') || s.chars().count() > MAX_FIELD_CHARS {
        errors.insert(
            field.to_owned(),
            "must be at most 200 characters, without NUL",
        );
        return None;
    }
    Some(s.to_owned())
}

fn country(value: &serde_json::Value, errors: &mut FieldErrors) -> Option<String> {
    match value.as_str() {
        Some(s) if s.len() == 2 && s.bytes().all(|b| b.is_ascii_uppercase()) => Some(s.to_owned()),
        _ => {
            errors.insert(
                "country".to_owned(),
                "must be an ISO 3166-1 alpha-2 code (two capital letters)",
            );
            None
        }
    }
}

fn boolean(value: &serde_json::Value, errors: &mut FieldErrors) -> Option<bool> {
    let b = value.as_bool();
    if b.is_none() {
        errors.insert("is_default".to_owned(), "must be a boolean");
    }
    b
}

/// Reads the members of an `AddressCreate` or `AddressPatch` body into `patch`.
fn read(body: &Body, errors: &mut FieldErrors) -> AddressPatch {
    let mut patch = AddressPatch::default();
    for (key, value) in body {
        match key.as_str() {
            "name" => patch.name = text(key, value, errors),
            "street" => patch.street = text(key, value, errors),
            "city" => patch.city = text(key, value, errors),
            "postcode" => patch.postcode = text(key, value, errors),
            "country" => patch.country = country(value, errors),
            "is_default" => patch.is_default = boolean(value, errors),
            other => {
                errors.insert(other.to_owned(), "unknown field");
            }
        }
    }
    patch
}

/// Validates an `AddressCreate` body. `is_default` absent means false.
pub fn validate_create(body: &Body) -> Result<NewAddress, FieldErrors> {
    let mut errors = FieldErrors::new();
    let p = read(body, &mut errors);
    for field in ["name", "street", "city", "postcode", "country"] {
        if !body.contains_key(field) {
            errors.insert(field.to_owned(), "required");
        }
    }
    match (p.name, p.street, p.city, p.postcode, p.country) {
        (Some(name), Some(street), Some(city), Some(postcode), Some(country))
            if errors.is_empty() =>
        {
            Ok(NewAddress {
                name,
                query: GeocodeQuery {
                    street,
                    city,
                    postcode,
                    country,
                },
                is_default: p.is_default.unwrap_or(false),
            })
        }
        _ => Err(errors),
    }
}

/// Validates an `AddressPatch` body: at least one member, every member valid.
pub fn validate_patch(body: &Body) -> Result<AddressPatch, FieldErrors> {
    let mut errors = FieldErrors::new();
    if body.is_empty() {
        errors.insert("body".to_owned(), "send at least one field");
        return Err(errors);
    }
    let patch = read(body, &mut errors);
    if errors.is_empty() {
        Ok(patch)
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests;
