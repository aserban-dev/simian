//! Story 5-3 QA (FR-33, NFR-S4, NFR-C2, T-1): gaps left by `addresses.rs`. Store
//! outages on every write, the database's own one-default guard, exact coordinate
//! round trips, and the stored read that ordering (story 5-5) will use, which never
//! geocodes. A counting fake geocoder; no test contacts Google (T-3). The DB tests need
//! `DATABASE_URL` (`#[sqlx::test]`, C-B1).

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
use uuid::Uuid;

const T: Duration = Duration::from_secs(5);
const LIST: &str = "/me/addresses";
const ONE: &str = "/me/addresses/{id}";

#[derive(Default)]
struct FakeGeocoder {
    calls: AtomicUsize,
    script: Mutex<VecDeque<Result<GeoPoint, GeocodeError>>>,
}

impl FakeGeocoder {
    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
    fn then(&self, r: Result<GeoPoint, GeocodeError>) {
        self.script.lock().unwrap().push_back(r);
    }
}

impl Geocoder for FakeGeocoder {
    fn geocode<'a>(&'a self, _query: &'a GeocodeQuery) -> GeocodeFuture<'a> {
        Box::pin(async move {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.script
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or(Ok(GeoPoint::new(40.4168, -3.7038).unwrap()))
        })
    }
}

fn setup(pool: &PgPool) -> (simian_api::AppState, Arc<FakeGeocoder>) {
    let accounts = Arc::new(PgAccountStore::new(pool.clone(), T));
    let fake = Arc::new(FakeGeocoder::default());
    let mut state = state(pool.clone(), auth(source(), accounts));
    state.geocoder = Some(fake.clone());
    (state, fake)
}

fn home(name: &str) -> String {
    json!({"name": name, "street": "Calle Mayor 1", "city": "Madrid", "postcode": "28013", "country": "ES"})
        .to_string()
}

async fn create(state: &simian_api::AppState, uid: &str, name: &str) -> Value {
    let r = call_bearer(state, "POST", LIST, &token(uid), Some(&home(name))).await;
    assert_eq!(r.status, StatusCode::CREATED, "{}", r.body);
    assert_contract(LIST, "post", &r);
    r.body
}

async fn user_id(pool: &PgPool, uid: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM users WHERE firebase_uid = $1")
        .bind(uid)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// AC-1: a store outage on create, edit or delete is 503 `unavailable`, never a 500
/// or a partial answer. The account store is in memory, so only the address store is down.
#[tokio::test]
async fn story_5_3_ac1_store_down_writes_are_503_unavailable() {
    let accounts = Arc::new(MemoryAccounts::default());
    let mut state = state(dead_pool(), auth(source(), accounts));
    state.db_timeout = Duration::from_millis(200);
    let fake = Arc::new(FakeGeocoder::default());
    state.geocoder = Some(fake.clone());
    let id = Uuid::now_v7();
    let one = format!("/me/addresses/{id}");
    let bearer = token("uid-1");

    let r = call_bearer(&state, "POST", LIST, &bearer, Some(&home("A"))).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_contract(LIST, "post", &r);
    assert_eq!(r.body["code"], "unavailable");

    for body in [r#"{"street": "Other 2"}"#, r#"{"name": "N"}"#] {
        let r = call_bearer(&state, "PATCH", &one, &bearer, Some(body)).await;
        assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_contract(ONE, "patch", &r);
        assert_eq!(r.body["code"], "unavailable");
    }
    // PATCH reads the stored row before geocoding, so an outage never pays a geocode.
    assert_eq!(fake.calls(), 1, "only the create geocoded");

    let r = call_bearer(&state, "DELETE", &one, &bearer, None).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_contract(ONE, "delete", &r);
    assert_eq!(r.body["code"], "unavailable");
}

/// AC-1, NFR-S4: the database itself refuses a second default for one user, so the
/// one-default rule does not rest on the handler alone.
#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac1_database_refuses_a_second_default(pool: PgPool) {
    let (state, _) = setup(&pool);
    create(&state, "uid-1", "A").await;
    let user = user_id(&pool, "uid-1").await;
    let second = sqlx::query(
        "INSERT INTO addresses (id, user_id, name, street, city, postcode, country, is_default, lat, lng) \
         VALUES ($1, $2, 'B', 's', 'c', 'p', 'ES', true, 0, 0)",
    )
    .bind(Uuid::now_v7())
    .bind(user)
    .execute(&pool)
    .await;
    let err = second.expect_err("a second default must be refused");
    let db = err.as_database_error().expect("a database error");
    assert_eq!(db.code().as_deref(), Some("23505"), "unique violation");

    // Another user's default is independent.
    create(&state, "uid-2", "X").await;
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM addresses WHERE is_default")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 2);
}

/// AC-2: the geocoder's coordinates are stored and returned exactly, including the
/// range edges, on create and on an edit that relocates.
#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac2_coordinates_round_trip_exactly(pool: PgPool) {
    let (state, geo) = setup(&pool);
    let points = [
        (40.416_775_400_000_01, -3.703_790_2),
        (90.0, -180.0),
        (-90.0, 180.0),
        (0.0, 0.0),
    ];
    let mut ids = Vec::new();
    for (i, (lat, lng)) in points.iter().enumerate() {
        geo.then(Ok(GeoPoint::new(*lat, *lng).unwrap()));
        let a = create(&state, "uid-1", &format!("P{i}")).await;
        assert_eq!(a["location"]["lat"].as_f64(), Some(*lat));
        assert_eq!(a["location"]["lng"].as_f64(), Some(*lng));
        ids.push(Uuid::parse_str(a["id"].as_str().unwrap()).unwrap());
    }
    let user = user_id(&pool, "uid-1").await;
    for (id, (lat, lng)) in ids.iter().zip(points) {
        let stored = simian_store::addresses::get(&pool, T, user, *id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored.location, GeoPoint::new(lat, lng).unwrap());
    }

    geo.then(Ok(GeoPoint::new(-33.868_820, 151.209_296).unwrap()));
    let r = call_bearer(
        &state,
        "PATCH",
        &format!("/me/addresses/{}", ids[0]),
        &token("uid-1"),
        Some(r#"{"street": "George St 1", "country": "AU"}"#),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_contract(ONE, "patch", &r);
    assert_eq!(
        r.body["location"],
        json!({"lat": -33.868_820, "lng": 151.209_296})
    );
    assert_eq!(geo.calls(), points.len() + 1, "one geocode per save");
}

/// AC-2, NFR-C2: the stored read that ordering uses (`store::addresses::get`) and the
/// list return the saved text and coordinates without a geocoder, and are scoped to the
/// caller (NFR-S4): another user's id reads as absent.
#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac2_stored_reads_never_geocode_and_are_owner_scoped(pool: PgPool) {
    let (mut state, geo) = setup(&pool);
    let a = create(&state, "uid-owner", "Home").await;
    let id = Uuid::parse_str(a["id"].as_str().unwrap()).unwrap();
    assert_eq!(geo.calls(), 1);
    let owner = user_id(&pool, "uid-owner").await;
    create(&state, "uid-other", "Other").await;
    let other = user_id(&pool, "uid-other").await;

    // With no geocoder at all, reads still answer from the stored row.
    state.geocoder = None;
    let stored = simian_store::addresses::get(&pool, T, owner, id)
        .await
        .unwrap()
        .expect("the owner's address");
    assert_eq!(stored.street, "Calle Mayor 1");
    assert_eq!(stored.country, "ES");
    assert!(stored.is_default);
    assert_eq!(stored.location, GeoPoint::new(40.4168, -3.7038).unwrap());
    assert_eq!(
        simian_store::addresses::get(&pool, T, other, id)
            .await
            .unwrap(),
        None,
        "another user's address reads as absent"
    );
    let r = call_bearer(&state, "GET", LIST, &token("uid-owner"), None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_contract(LIST, "get", &r);
    assert_eq!(r.body["items"][0]["location"], a["location"]);
    assert_eq!(
        simian_store::addresses::list(&pool, T, other)
            .await
            .unwrap()
            .len(),
        1,
        "each user sees only their own"
    );
    assert_eq!(geo.calls(), 2, "reads never geocode");
}

/// AC-3: a failed geocode on an edit keeps the old text, coordinates and default, and
/// a failed first create leaves the user with no address and so no default.
#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_5_3_ac3_failed_geocode_keeps_state_and_default(pool: PgPool) {
    let (state, geo) = setup(&pool);
    geo.then(Err(GeocodeError::NoMatch));
    let r = call_bearer(&state, "POST", LIST, &token("uid-1"), Some(&home("A"))).await;
    assert_eq!(r.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_contract(LIST, "post", &r);
    assert_eq!(r.body["code"], "geocode_no_match");

    let a = create(&state, "uid-1", "A").await;
    assert_eq!(
        a["is_default"], true,
        "the first saved address is the default"
    );
    let b = create(&state, "uid-1", "B").await;
    let b_id = b["id"].as_str().unwrap();
    for err in [
        GeocodeError::NoMatch,
        GeocodeError::Unavailable("outbound_throttled"),
    ] {
        geo.then(Err(err));
        let r = call_bearer(
            &state,
            "PATCH",
            &format!("/me/addresses/{b_id}"),
            &token("uid-1"),
            Some(r#"{"street": "Moved 9", "is_default": true}"#),
        )
        .await;
        assert!(
            matches!(
                r.status,
                StatusCode::UNPROCESSABLE_ENTITY | StatusCode::SERVICE_UNAVAILABLE
            ),
            "{}",
            r.status
        );
        assert_contract(ONE, "patch", &r);
    }
    let r = call_bearer(&state, "GET", LIST, &token("uid-1"), None).await;
    let items = r.body["items"].as_array().unwrap();
    assert_eq!(items[0]["is_default"], true, "A is still the default");
    assert_eq!(items[1], b, "B is unchanged");
}
