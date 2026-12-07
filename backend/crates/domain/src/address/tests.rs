use serde_json::json;

use super::*;

fn body(v: serde_json::Value) -> Body {
    v.as_object().unwrap().clone()
}

fn valid() -> serde_json::Value {
    json!({"name": "Home", "street": "Calle Mayor 1", "city": "Madrid", "postcode": "28013", "country": "ES"})
}

#[test]
fn story_5_3_geo_point_is_range_checked() {
    assert!(GeoPoint::new(40.4, -3.7).is_some());
    assert!(GeoPoint::new(90.0, 180.0).is_some());
    assert!(GeoPoint::new(-90.0, -180.0).is_some());
    assert!(GeoPoint::new(90.1, 0.0).is_none());
    assert!(GeoPoint::new(0.0, -180.1).is_none());
    assert!(GeoPoint::new(f64::NAN, 0.0).is_none());
    assert!(GeoPoint::new(0.0, f64::INFINITY).is_none());
}

#[test]
fn story_5_3_ac1_create_defaults_is_default_to_false() {
    let a = validate_create(&body(valid())).unwrap();
    assert_eq!(a.name, "Home");
    assert_eq!(a.query.country, "ES");
    assert!(!a.is_default);
    let mut v = valid();
    v["is_default"] = json!(true);
    assert!(validate_create(&body(v)).unwrap().is_default);
}

#[test]
fn story_5_3_create_rejects_missing_blank_bad_country_unknown_and_null() {
    let cases: [(&str, serde_json::Value); 7] = [
        (
            "street",
            json!({"name": "a", "city": "b", "postcode": "c", "country": "ES"}),
        ),
        (
            "city",
            json!({"name": "a", "street": "x", "city": "  ", "postcode": "c", "country": "ES"}),
        ),
        (
            "country",
            json!({"name": "a", "street": "x", "city": "b", "postcode": "c", "country": "es"}),
        ),
        (
            "country",
            json!({"name": "a", "street": "x", "city": "b", "postcode": "c", "country": "ESP"}),
        ),
        (
            "extra",
            json!({"name": "a", "street": "x", "city": "b", "postcode": "c", "country": "ES", "extra": 1}),
        ),
        (
            "name",
            json!({"name": null, "street": "x", "city": "b", "postcode": "c", "country": "ES"}),
        ),
        (
            "is_default",
            json!({"name": "a", "street": "x", "city": "b", "postcode": "c", "country": "ES", "is_default": null}),
        ),
    ];
    for (field, v) in cases {
        let errors = validate_create(&body(v.clone())).unwrap_err();
        assert!(errors.contains_key(field), "{v}: {errors:?}");
    }
}

#[test]
fn story_5_3_text_fields_are_capped_and_refuse_nul() {
    let mut v = valid();
    v["name"] = json!("x".repeat(MAX_FIELD_CHARS));
    assert!(validate_create(&body(v.clone())).is_ok());
    v["name"] = json!("x".repeat(MAX_FIELD_CHARS + 1));
    assert!(validate_create(&body(v.clone())).is_err());
    v["name"] = json!("a\0b");
    assert!(validate_create(&body(v)).is_err());
}

#[test]
fn story_5_3_patch_needs_one_valid_member() {
    assert!(
        validate_patch(&body(json!({})))
            .unwrap_err()
            .contains_key("body")
    );
    assert!(validate_patch(&body(json!({"city": ""}))).is_err());
    assert!(validate_patch(&body(json!({"is_default": "yes"}))).is_err());
    assert!(validate_patch(&body(json!({"bogus": 1}))).is_err());
    let p = validate_patch(&body(json!({"name": "Work"}))).unwrap();
    assert!(!p.needs_geocode());
    let p = validate_patch(&body(json!({"is_default": true}))).unwrap();
    assert!(!p.needs_geocode());
    for field in ADDRESS_FIELDS {
        let value = if field == "country" { "PT" } else { "New" };
        let p = validate_patch(&body(json!({ field: value }))).unwrap();
        assert!(p.needs_geocode(), "{field}");
    }
}

#[test]
fn story_5_3_ac2_patch_merges_over_stored_text() {
    let stored = validate_create(&body(valid())).unwrap().query;
    let p = validate_patch(&body(json!({"city": "Toledo", "postcode": "45001"}))).unwrap();
    let merged = p.merge(&stored);
    assert_eq!(merged.street, "Calle Mayor 1");
    assert_eq!(merged.city, "Toledo");
    assert_eq!(merged.postcode, "45001");
    assert_eq!(merged.country, "ES");
    assert_eq!(merged.line(), "Calle Mayor 1, 45001 Toledo");
}

#[test]
fn story_5_3_geocode_error_codes() {
    assert_eq!(GeocodeError::NoMatch.code(), "geocode_no_match");
    assert_eq!(
        GeocodeError::Unavailable("outbound_timeout").code(),
        "outbound_timeout"
    );
}
