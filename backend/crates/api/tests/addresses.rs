//! Story 5-3 (FR-33, AD-10, NFR-S4): `/me/addresses` over PostgreSQL with a counting
//! fake geocoder (no test contacts Google, T-3). Needs `DATABASE_URL` (`#[sqlx::test]`,
//! C-B1); every response with a body is validated against the contract.

mod support;

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::StatusCode;
use serde_json::{Value, json};
use simian_domain::address::{GeoPoint, GeocodeError, GeocodeFuture, GeocodeQuery, Geocoder};
use simian_store::PgPool;
use simian_store::users::PgAccountStore;
use support::auth::*;

const T: Duration = Duration::from_secs(5);
const LIST: &str = "/me/addresses";
const ONE: &str = "/me/addresses/{id}";

/// Answers from a script (default: a fixed point) and counts calls.
#[derive(Default)]
struct FakeGeocoder {
    calls: AtomicUsize,
    script: Mutex<VecDeque<Result<GeoPoint, GeocodeError>>>,
    seen: Mutex<Vec<GeocodeQuery>>,
}

impl FakeGeocoder {
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
    fn then(&self, r: Result<GeoPoint, GeocodeError>) {
        self.script.lock().unwrap().push_back(r);
    }
    fn last(&self) -> GeocodeQuery {
        self.seen.lock().unwrap().last().cloned().unwrap()
    }
}

impl Geocoder for FakeGeocoder {
    fn geocode<'a>(&'a self, query: &'a GeocodeQuery) -> GeocodeFuture<'a> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.seen.lock().unwrap().push(query.clone());
            self.script
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or(Ok(point(40.4168, -3.7038)))
        })
    }
}

fn point(lat: f64, lng: f64) -> GeoPoint {
    GeoPoint::new(lat, lng).unwrap()
}

fn setup(pool: &PgPool) -> (simian_api::AppState, Arc<FakeGeocoder>) {
    let accounts = Arc::new(PgAccountStore::new(pool.clone(), T));
    let fake = Arc::new(FakeGeocoder::default());
    let mut state = state(pool.clone(), auth(source(), accounts));
    state.geocoder = Some(fake.clone());
    (state, fake)
}

fn home() -> Value {
    json!({"name": "Home", "street": "Calle Mayor 1", "city": "Madrid", "postcode": "28013", "country": "ES"})
}

fn named(name: &str) -> Value {
    let mut v = home();
    v["name"] = json!(name);
    v
}

async fn create(state: &simian_api::AppState, uid: &str, body: &Value) -> Reply {
    let r = call_bearer(state, "POST", LIST, &token(uid), Some(&body.to_string())).await;
    assert_contract(LIST, "post", &r);
    r
}

async fn patch(state: &simian_api::AppState, uid: &str, id: &str, body: &str) -> Reply {
    let r = call_bearer(
        state,
        "PATCH",
        &format!("/me/addresses/{id}"),
        &token(uid),
        Some(body),
    )
    .await;
    assert_contract(ONE, "patch", &r);
    r
}

async fn delete(state: &simian_api::AppState, uid: &str, id: &str) -> Reply {
    let r = call_bearer(
        state,
        "DELETE",
        &format!("/me/addresses/{id}"),
        &token(uid),
        None,
    )
    .await;
    if r.status != StatusCode::NO_CONTENT {
        assert_contract(ONE, "delete", &r);
    }
    r
}

async fn list(state: &simian_api::AppState, uid: &str) -> Vec<Value> {
    let r = call_bearer(state, "GET", LIST, &token(uid), None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_contract(LIST, "get", &r);
    r.body["items"].as_array().unwrap().clone()
}

fn defaults(items: &[Value]) -> Vec<String> {
    items
        .iter()
        .filter(|a| a["is_default"] == true)
        .map(|a| a["name"].as_str().unwrap().to_owned())
        .collect()
}

/// Every row of the table, for "nothing changed" checks.
async fn snapshot(pool: &PgPool) -> String {
    sqlx::query_scalar("SELECT coalesce(string_agg(a::text, '|' ORDER BY id), '') FROM addresses a")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC-1: whenever a user has addresses, exactly one is the default.
async fn assert_one_default(pool: &PgPool) {
    let bad: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM (SELECT user_id FROM addresses GROUP BY user_id HAVING count(*) FILTER (WHERE is_default) <> 1) x",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    assert_eq!(bad, 0, "a user without exactly one default");
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac1_ac2_create_geocodes_once_and_keeps_one_default(pool: PgPool) {
    let (state, geo) = setup(&pool);
    let a = create(&state, "uid-1", &named("A")).await;
    assert_eq!(a.status, StatusCode::CREATED);
    assert_eq!(a.body["is_default"], true, "first address is the default");
    assert_eq!(a.body["location"], json!({"lat": 40.4168, "lng": -3.7038}));
    assert_eq!(a.body["country"], "ES");
    let id = a.body["id"].as_str().unwrap();
    assert_eq!(uuid::Uuid::parse_str(id).unwrap().get_version_num(), 7);
    assert_eq!(geo.calls(), 1);
    assert_eq!(geo.last().street, "Calle Mayor 1");

    let b = create(&state, "uid-1", &named("B")).await;
    assert_eq!(b.body["is_default"], false);
    let mut c_body = named("C");
    c_body["is_default"] = json!(true);
    let c = create(&state, "uid-1", &c_body).await;
    assert_eq!(c.status, StatusCode::CREATED);
    assert_eq!(c.body["is_default"], true);
    assert_eq!(geo.calls(), 3);
    assert_one_default(&pool).await;

    let items = list(&state, "uid-1").await;
    let names: Vec<_> = items.iter().map(|a| a["name"].clone()).collect();
    assert_eq!(names, [json!("A"), json!("B"), json!("C")], "oldest first");
    assert_eq!(defaults(&items), ["C"]);
    assert_eq!(geo.calls(), 3, "a list never geocodes");

    // A first address created with is_default false is still the default.
    let other = create(&state, "uid-2", &json!({"name": "X", "street": "s", "city": "c", "postcode": "p", "country": "PT", "is_default": false})).await;
    assert_eq!(other.body["is_default"], true);
    assert_eq!(list(&state, "uid-2").await.len(), 1);
    assert_one_default(&pool).await;
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_bad_bodies_are_400_without_geocode_or_row(pool: PgPool) {
    let (state, geo) = setup(&pool);
    let bodies = [
        (json!({"name": "a", "city": "b", "postcode": "c", "country": "ES"}).to_string(), "street"),
        (json!({"name": " ", "street": "x", "city": "b", "postcode": "c", "country": "ES"}).to_string(), "name"),
        (json!({"name": "a", "street": "x", "city": "b", "postcode": "c", "country": "Spain"}).to_string(), "country"),
        (json!({"name": "a", "street": "x", "city": "b", "postcode": "c", "country": "ES", "zip": "1"}).to_string(), "zip"),
        (json!({"name": "a", "street": null, "city": "b", "postcode": "c", "country": "ES"}).to_string(), "street"),
        ("[1]".to_owned(), "body"),
        ("not json".to_owned(), "body"),
    ];
    for (body, field) in bodies {
        let r = call_bearer(&state, "POST", LIST, &token("uid-1"), Some(&body)).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{body}");
        assert_contract(LIST, "post", &r);
        assert_eq!(r.body["code"], "validation_failed");
        assert!(r.body["fields"][field].is_string(), "{body}: {}", r.body);
    }
    assert_eq!(snapshot(&pool).await, "");

    let a = create(&state, "uid-1", &home()).await;
    let id = a.body["id"].as_str().unwrap().to_owned();
    let before = snapshot(&pool).await;
    let calls = geo.calls();
    for (body, field) in [
        ("{}", "body"),
        (r#"{"city": ""}"#, "city"),
        (r#"{"country": "es"}"#, "country"),
        (r#"{"is_default": null}"#, "is_default"),
        (r#"{"id": "x"}"#, "id"),
        ("true", "body"),
    ] {
        let r = patch(&state, "uid-1", &id, body).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{body}");
        assert!(r.body["fields"][field].is_string(), "{body}: {}", r.body);
    }
    assert_eq!(geo.calls(), calls);
    assert_eq!(snapshot(&pool).await, before);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac3_no_match_is_422_and_changes_nothing(pool: PgPool) {
    let (state, geo) = setup(&pool);
    geo.then(Err(GeocodeError::NoMatch));
    let r = create(&state, "uid-1", &home()).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["code"], "geocode_no_match");
    assert_eq!(snapshot(&pool).await, "");

    let a = create(&state, "uid-1", &home()).await;
    let id = a.body["id"].as_str().unwrap().to_owned();
    let before = snapshot(&pool).await;
    geo.then(Err(GeocodeError::NoMatch));
    let r = patch(&state, "uid-1", &id, r#"{"city": "Nowhere", "name": "N"}"#).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(r.body["code"], "geocode_no_match");
    assert_eq!(snapshot(&pool).await, before);
    assert_eq!(geo.calls(), 3);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac3_unavailable_geocoder_is_503_and_changes_nothing(pool: PgPool) {
    let (state, geo) = setup(&pool);
    let a = create(&state, "uid-1", &home()).await;
    let id = a.body["id"].as_str().unwrap().to_owned();
    let before = snapshot(&pool).await;
    for code in [
        "outbound_throttled",
        "outbound_timeout",
        "geocode_status_error",
    ] {
        geo.then(Err(GeocodeError::Unavailable(code)));
        let r = create(&state, "uid-1", &named("B")).await;
        assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(r.body["code"], "unavailable");
        geo.then(Err(GeocodeError::Unavailable(code)));
        let r = patch(&state, "uid-1", &id, r#"{"street": "Other 2"}"#).await;
        assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    }
    assert_eq!(snapshot(&pool).await, before);

    // No key configured: no geocoder at all.
    let mut off = state.clone();
    off.geocoder = None;
    let r = create(&off, "uid-1", &named("B")).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    let r = patch(&off, "uid-1", &id, r#"{"postcode": "1"}"#).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    // A name-only edit needs no geocoder.
    let r = patch(&off, "uid-1", &id, r#"{"name": "Casa"}"#).await;
    assert_eq!(r.status, StatusCode::OK);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac3_switched_off_google_geocoder_is_503_without_io(pool: PgPool) {
    use simian_domain::flags::Flags;
    use simian_integrations::geocoding::{ApiKey, GoogleGeocoder};
    use simian_integrations::http::OutboundClient;
    let (mut state, _) = setup(&pool);
    let (flags, _) =
        Flags::from_rows([("systems.geocoding.enabled".to_owned(), Value::Bool(false))]);
    let systems = Arc::new(simian_store::systems::PgSystemState::new(pool.clone(), T));
    // The switch is checked before any I/O, so nothing leaves the process.
    let client = OutboundClient::new(Arc::new(flags), systems).unwrap();
    state.geocoder = Some(Arc::new(GoogleGeocoder::new(
        Arc::new(client),
        ApiKey::new("unused-key").unwrap(),
    )));
    let r = create(&state, "uid-1", &home()).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.body["code"], "unavailable");
    assert_eq!(snapshot(&pool).await, "");
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac2_patch_geocodes_only_address_fields(pool: PgPool) {
    let (state, geo) = setup(&pool);
    let a = create(&state, "uid-1", &home()).await;
    let id = a.body["id"].as_str().unwrap().to_owned();
    let location = a.body["location"].clone();

    let r = patch(&state, "uid-1", &id, r#"{"name": "Casa"}"#).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["name"], "Casa");
    assert_eq!(r.body["location"], location);
    let r = patch(&state, "uid-1", &id, r#"{"is_default": true}"#).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["is_default"], true);
    assert_eq!(geo.calls(), 1, "name and default edits do not geocode");

    geo.then(Ok(point(39.8628, -4.0273)));
    let r = patch(
        &state,
        "uid-1",
        &id,
        r#"{"city": "Toledo", "postcode": "45001", "name": "Toledo flat"}"#,
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(geo.calls(), 2, "one geocode for one edit");
    let q = geo.last();
    assert_eq!(
        (
            q.street.as_str(),
            q.city.as_str(),
            q.postcode.as_str(),
            q.country.as_str()
        ),
        ("Calle Mayor 1", "Toledo", "45001", "ES"),
        "the merged text is geocoded"
    );
    assert_eq!(r.body["city"], "Toledo");
    assert_eq!(r.body["street"], "Calle Mayor 1");
    assert_eq!(r.body["name"], "Toledo flat");
    assert_eq!(r.body["location"], json!({"lat": 39.8628, "lng": -4.0273}));
    assert_eq!(list(&state, "uid-1").await[0], r.body, "stored as returned");
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac1_default_moves_on_patch_and_delete(pool: PgPool) {
    let (state, _) = setup(&pool);
    let mut ids = Vec::new();
    for n in ["A", "B", "C"] {
        let r = create(&state, "uid-1", &named(n)).await;
        ids.push(r.body["id"].as_str().unwrap().to_owned());
    }
    assert_eq!(defaults(&list(&state, "uid-1").await), ["A"]);

    let r = patch(&state, "uid-1", &ids[2], r#"{"is_default": true}"#).await;
    assert_eq!(r.body["is_default"], true);
    assert_eq!(defaults(&list(&state, "uid-1").await), ["C"]);
    assert_one_default(&pool).await;

    // Unsetting the default hands it to the oldest other address.
    let r = patch(&state, "uid-1", &ids[2], r#"{"is_default": false}"#).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body["is_default"], false);
    assert_eq!(defaults(&list(&state, "uid-1").await), ["A"]);
    // is_default false on a non-default changes nothing.
    let r = patch(&state, "uid-1", &ids[1], r#"{"is_default": false}"#).await;
    assert_eq!(r.body["is_default"], false);
    assert_eq!(defaults(&list(&state, "uid-1").await), ["A"]);

    // Deleting the default promotes the oldest remaining one.
    assert_eq!(
        delete(&state, "uid-1", &ids[0]).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(defaults(&list(&state, "uid-1").await), ["B"]);
    assert_one_default(&pool).await;
    assert_eq!(
        delete(&state, "uid-1", &ids[0]).await.status,
        StatusCode::NOT_FOUND
    );
    // Deleting a non-default leaves the default alone.
    assert_eq!(
        delete(&state, "uid-1", &ids[2]).await.status,
        StatusCode::NO_CONTENT
    );
    let items = list(&state, "uid-1").await;
    assert_eq!(defaults(&items), ["B"]);

    // The only address stays the default even when asked not to be.
    let r = patch(&state, "uid-1", &ids[1], r#"{"is_default": false}"#).await;
    assert_eq!(r.body["is_default"], true);
    assert_eq!(
        delete(&state, "uid-1", &ids[1]).await.status,
        StatusCode::NO_CONTENT
    );
    assert!(list(&state, "uid-1").await.is_empty());
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac1_other_users_unknown_and_malformed_ids_are_404(pool: PgPool) {
    let (state, geo) = setup(&pool);
    let a = create(&state, "uid-owner", &home()).await;
    let id = a.body["id"].as_str().unwrap().to_owned();
    let before = snapshot(&pool).await;
    let calls = geo.calls();
    let unknown = uuid::Uuid::now_v7().to_string();
    for target in [id.as_str(), unknown.as_str(), "not-a-uuid"] {
        for body in [r#"{"street": "Elsewhere 9"}"#, r#"{"is_default": true}"#] {
            let r = patch(&state, "uid-thief", target, body).await;
            assert_eq!(r.status, StatusCode::NOT_FOUND, "{target}");
            assert_eq!(r.body["code"], "not_found");
        }
        let r = delete(&state, "uid-thief", target).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{target}");
        assert_eq!(r.body["code"], "not_found");
    }
    assert!(list(&state, "uid-thief").await.is_empty());
    assert_eq!(geo.calls(), calls, "a 404 never geocodes");
    assert_eq!(snapshot(&pool).await, before);
    assert_eq!(list(&state, "uid-owner").await.len(), 1);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_addresses_need_a_token(pool: PgPool) {
    let (state, geo) = setup(&pool);
    for (method, uri) in [
        ("GET", "/me/addresses".to_owned()),
        ("POST", "/me/addresses".to_owned()),
        ("PATCH", format!("/me/addresses/{}", uuid::Uuid::now_v7())),
        ("DELETE", format!("/me/addresses/{}", uuid::Uuid::now_v7())),
    ] {
        let r = call(&state, method, &uri, None, Some(&home().to_string())).await;
        assert_unauthenticated(&r);
    }
    assert_eq!(geo.calls(), 0);
}

#[tokio::test]
async fn story_5_3_list_with_store_down_is_503() {
    let accounts = Arc::new(MemoryAccounts::default());
    let mut state = state(dead_pool(), auth(source(), accounts));
    state.db_timeout = Duration::from_millis(200);
    let r = call_bearer(&state, "GET", LIST, &token("uid-1"), None).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_contract(LIST, "get", &r);
    assert_eq!(r.body["code"], "unavailable");
}

/// AC-1 under contention: two first creates at once both succeed and leave one default
/// (the `FOR UPDATE` lock on the user row serialises the default rule).
#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac1_concurrent_first_creates_keep_one_default(pool: PgPool) {
    let (state, geo) = setup(&pool);
    // Provision the user first so both writes contend on the same user row.
    assert_eq!(list(&state, "uid-c").await.len(), 0);
    let (body_a, body_b) = (named("A"), named("B"));
    let (a, b) = tokio::join!(
        create(&state, "uid-c", &body_a),
        create(&state, "uid-c", &body_b)
    );
    assert_eq!(a.status, StatusCode::CREATED);
    assert_eq!(b.status, StatusCode::CREATED);
    assert_eq!(geo.calls(), 2);
    let items = list(&state, "uid-c").await;
    assert_eq!(items.len(), 2);
    assert_eq!(defaults(&items).len(), 1);
    assert_one_default(&pool).await;
}

fn startup_config(url: &str, key: Option<&str>) -> simian_api::config::Config {
    simian_api::config::Config::from_lookup(|k| match k {
        "SIMIAN_DATABASE_URL" => Some(url.to_owned()),
        "SIMIAN_GEOCODING_API_KEY" => key.map(str::to_owned),
        _ => None,
    })
    .expect("config")
}

/// Startup wires the Google geocoder only when `SIMIAN_GEOCODING_API_KEY` is set.
#[sqlx::test(migrations = false)]
async fn story_5_3_ac2_startup_wires_geocoder_from_simian_variable(
    _opts: sqlx::postgres::PgPoolOptions,
    connect: sqlx::postgres::PgConnectOptions,
) {
    use sqlx::ConnectOptions;
    let url = connect.to_url_lossy().to_string();
    let on = simian_api::prepare_with(&startup_config(&url, Some("test-key")), None)
        .await
        .expect("startup");
    assert!(on.geocoder.is_some(), "key set: geocoder wired");
    let off = simian_api::prepare_with(&startup_config(&url, None), None)
        .await
        .expect("startup");
    assert!(off.geocoder.is_none(), "no key: no geocoder");
}
