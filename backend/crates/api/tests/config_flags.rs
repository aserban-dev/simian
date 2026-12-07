//! Story 2-2 edge cases for `GET /config` and the flags cache (AD-15, AD-21). Test names
//! carry the criterion they cover (T-1). Tests marked `#[sqlx::test]` (C-B1) need
//! `DATABASE_URL`; the others need no database.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use simian_api::config::client::{APPROVED, ROWS_BY_KEY, client_config, rows_by_key};
use simian_api::config::flags::{FlagsCache, reload_once};
use simian_api::{AppState, app};
use simian_domain::flags::{CLIENT_SWITCHES, Flags, LIMITS};
use simian_store::PgPool;
use tower::ServiceExt;

const TIMEOUT: Duration = Duration::from_secs(5);

fn all_rows_approved() -> BTreeSet<String> {
    ROWS_BY_KEY.values().flatten().cloned().collect()
}

/// The value at a dotted path of a JSON body.
fn at<'a>(body: &'a Value, path: &str) -> &'a Value {
    path.split('.')
        .fold(body, |node, part| node.get(part).unwrap_or(&Value::Null))
}

async fn get_config(state: AppState) -> Value {
    let response = app(state)
        .oneshot(Request::get("/config").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = http_body_util::BodyExt::collect(response.into_body())
        .await
        .unwrap()
        .to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

// ---- AC-3: the mapping file and the served body ----

#[test]
fn story_2_2_ac3_mapping_with_an_unknown_adapter_or_wrong_shape_is_rejected() {
    for yaml in [
        "",
        "not: [a, mapping",
        "keys: {maps.enabled: [maps]}",
        "adapters: {maps: [google_maps_sdk]}",
        "adapters: {maps: [google_maps_sdk]}\nkeys: {maps.enabled: [unknown]}",
        "adapters: {maps: google_maps_sdk}\nkeys: {maps.enabled: [maps]}",
        "adapters: {maps: [1]}\nkeys: {maps.enabled: [maps]}",
        "adapters: {maps: [google_maps_sdk]}\nkeys: {maps.enabled: maps}",
    ] {
        assert_eq!(rows_by_key(yaml), None, "{yaml:?}");
    }
}

#[test]
fn story_2_2_ac3_mapping_concatenates_the_rows_of_every_adapter_of_a_key() {
    let yaml = "\
adapters:
  core: [firebase]
  push: [firebase, fcm]
keys:
  push.enabled: [core, push]
  reviews.write_enabled: []
";
    let mapped = rows_by_key(yaml).expect("valid mapping");
    assert_eq!(
        mapped,
        BTreeMap::from([
            (
                "push.enabled".to_owned(),
                vec![
                    "firebase".to_owned(),
                    "firebase".to_owned(),
                    "fcm".to_owned()
                ]
            ),
            ("reviews.write_enabled".to_owned(), vec![]),
        ])
    );
}

#[test]
fn story_2_2_ac3_nothing_approved_forces_every_key_with_an_external_system_false() {
    let (flags, _) = Flags::from_rows([]);
    let body = client_config(&flags, &ROWS_BY_KEY, &BTreeSet::new());
    for key in CLIENT_SWITCHES {
        let expected = ROWS_BY_KEY[key].is_empty();
        assert_eq!(at(&body, key), &Value::Bool(expected), "{key}");
    }
}

#[test]
fn story_2_2_ac3_body_nests_dotted_keys_and_has_no_other_top_level_member() {
    let (flags, _) = Flags::from_rows([]);
    let body = client_config(&flags, &ROWS_BY_KEY, &all_rows_approved());
    let top: BTreeSet<&str> = body
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let want: BTreeSet<&str> = CLIENT_SWITCHES
        .iter()
        .chain(LIMITS.iter().map(|(k, _)| k))
        .map(|k| k.split('.').next().unwrap())
        .collect();
    assert_eq!(top, want);
    assert_eq!(
        body["auth"]["providers"],
        json!({"google": true, "facebook": true, "apple": true})
    );
    assert!(body.get("systems").is_none(), "server-only keys stay out");
}

#[test]
fn story_2_2_ac3_a_system_switch_does_not_change_the_served_body() {
    let approved = all_rows_approved();
    let (on, _) = Flags::from_rows([]);
    let (off, dropped) = Flags::from_rows(
        simian_domain::systems::System::ALL
            .iter()
            .map(|s| (s.switch_key(), json!(false))),
    );
    assert_eq!(dropped, 0);
    assert_eq!(
        client_config(&on, &ROWS_BY_KEY, &approved),
        client_config(&off, &ROWS_BY_KEY, &approved)
    );
}

// ---- AC-4: served limits never exceed the defaults ----

#[test]
fn story_2_2_ac4_served_limits_are_the_lowered_values_or_the_defaults() {
    let (flags, dropped) = Flags::from_rows([
        ("ratelimit.user_per_minute".to_owned(), json!(1)),
        ("ratelimit.user_burst".to_owned(), json!(31)),
    ]);
    assert_eq!(dropped, 1);
    let body = client_config(&flags, &ROWS_BY_KEY, &APPROVED);
    assert_eq!(
        body["ratelimit"],
        json!({
            "user_per_minute": 1,
            "user_burst": 30,
            "orders_per_minute": 10,
            "reviews_per_minute": 10
        })
    );
}

// ---- AC-1 with a database: the table drives the served body ----

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_2_ac1_a_reloaded_row_changes_get_config(pool: PgPool) {
    let cache = FlagsCache::default();
    let state = AppState {
        pool: pool.clone(),
        db_timeout: TIMEOUT,
        flags: cache.clone(),
        auth: Default::default(),
        geocoder: None,
        integrity: Default::default(),
    };
    reload_once(&pool, TIMEOUT, &cache).await.unwrap();
    let before = get_config(state.clone()).await;
    assert_eq!(at(&before, "reviews.write_enabled"), &json!(true));
    assert_eq!(at(&before, "ratelimit.user_burst"), &json!(30));

    simian_store::flags::set(&pool, TIMEOUT, "reviews.write_enabled", &json!(false))
        .await
        .unwrap();
    simian_store::flags::set(&pool, TIMEOUT, "ratelimit.user_burst", &json!(7))
        .await
        .unwrap();
    let stale = get_config(state.clone()).await;
    assert_eq!(stale, before, "nothing changes before the next reload");

    reload_once(&pool, TIMEOUT, &cache).await.unwrap();
    let after = get_config(state).await;
    assert_eq!(at(&after, "reviews.write_enabled"), &json!(false));
    assert_eq!(at(&after, "ratelimit.user_burst"), &json!(7));
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_2_ac1_a_deleted_row_returns_to_its_default_at_the_next_reload(pool: PgPool) {
    simian_store::flags::set(&pool, TIMEOUT, "maps.enabled", &json!(false))
        .await
        .unwrap();
    let cache = FlagsCache::default();
    reload_once(&pool, TIMEOUT, &cache).await.unwrap();
    assert!(!cache.snapshot().switch("maps.enabled"));

    sqlx::query("DELETE FROM flags WHERE key = 'maps.enabled'")
        .execute(&pool)
        .await
        .unwrap();
    reload_once(&pool, TIMEOUT, &cache).await.unwrap();
    assert!(cache.snapshot().switch("maps.enabled"));
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_2_ac1_flags_table_refuses_malformed_keys(pool: PgPool) {
    for key in [
        "maps",
        "Maps.enabled",
        "maps..enabled",
        ".maps",
        "maps.enabled.",
    ] {
        let result = simian_store::flags::set(&pool, TIMEOUT, key, &json!(true)).await;
        assert!(result.is_err(), "{key:?} was accepted");
    }
    simian_store::flags::set(&pool, TIMEOUT, "maps.enabled", &json!(true))
        .await
        .unwrap();
    assert_eq!(
        simian_store::flags::load_all(&pool, TIMEOUT).await.unwrap(),
        vec![("maps.enabled".to_owned(), json!(true))]
    );
}
