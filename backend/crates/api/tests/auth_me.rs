//! Story 4-2 (FR-5, FR-8, AD-5): `AuthUser` and `/me` over PostgreSQL. Needs
//! `DATABASE_URL` (`#[sqlx::test]`, C-B1); responses are validated against the contract.

mod support;

use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use serde_json::json;
use simian_domain::account::{AccountError, AccountStore, PreferencesPatch, ProviderProfile};
use simian_store::PgPool;
use simian_store::users::PgAccountStore;
use support::auth::*;

const T: Duration = Duration::from_secs(5);

fn setup(pool: &PgPool) -> simian_api::AppState {
    let accounts = Arc::new(PgAccountStore::new(pool.clone(), T));
    state(pool.clone(), auth(source(), accounts))
}

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac1_first_call_creates_one_row_and_repeat_reuses_it(pool: PgPool) {
    let state = setup(&pool);
    let t = token("uid-1");
    let first = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(first.status, StatusCode::OK);
    assert_contract("/me", "get", &first);
    assert_eq!(first.body["language"], "en");
    assert_eq!(first.body["currency"], "EUR");
    assert_eq!(first.body["notifications_enabled"], false);
    assert_eq!(first.body["display_name"], "Ada Example");
    assert_eq!(first.body["email"], "ada@example.test");
    assert_eq!(first.body["avatar_url"], "https://img.example.test/ada.png");
    let id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    let second = call_bearer(&state, "GET", "/me", &t, None).await;
    assert_eq!(second.body, first.body);
    assert_eq!(count(&pool).await, 1);
    let again: uuid::Uuid = sqlx::query_scalar("SELECT id FROM users")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(id, again);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac1_concurrent_first_calls_make_one_row(pool: PgPool) {
    let store = PgAccountStore::new(pool.clone(), T);
    let marker = marker_key().marker("uid-race");
    let profile = ProviderProfile::default();
    let (a, b) = tokio::join!(
        store.provision("uid-race", &marker, &profile),
        store.provision("uid-race", &marker, &profile)
    );
    assert_eq!(a.unwrap().id, b.unwrap().id);
    assert_eq!(count(&pool).await, 1);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac2_every_refusal_is_401_and_writes_no_row(pool: PgPool) {
    let state = setup(&pool);
    sqlx::query("INSERT INTO deletion_markers (marker) VALUES ($1)")
        .bind(marker_key().marker("uid-gone").to_vec())
        .execute(&pool)
        .await
        .unwrap();
    let ok = claims("uid-1");
    let mut expired = ok.clone();
    expired["exp"] = json!(NOW);
    let tokens = [
        token("uid-gone"),
        keys().other.sign(&header(KID), &ok),
        keys()
            .signer
            .sign(&json!({"alg": "HS256", "kid": KID}), &ok),
        keys().signer.sign(&header("nope"), &ok),
        keys().signer.sign(&header(KID), &expired),
    ];
    for t in tokens {
        assert_unauthenticated(&call_bearer(&state, "GET", "/me", &t, None).await);
    }
    assert_unauthenticated(&call(&state, "GET", "/me", None, None).await);
    assert_unauthenticated(&call(&state, "GET", "/me", Some("Basic eA=="), None).await);
    let unconfigured = support::auth::state(pool.clone(), Default::default());
    assert_unauthenticated(&call_bearer(&unconfigured, "GET", "/me", &token("uid-1"), None).await);
    assert_eq!(count(&pool).await, 0);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac2_provision_of_deleted_uid_is_refused(pool: PgPool) {
    let store = PgAccountStore::new(pool.clone(), T);
    let marker = marker_key().marker("uid-gone");
    sqlx::query("INSERT INTO deletion_markers (marker) VALUES ($1)")
        .bind(marker.to_vec())
        .execute(&pool)
        .await
        .unwrap();
    let r = store
        .provision("uid-gone", &marker, &ProviderProfile::default())
        .await;
    assert_eq!(r.unwrap_err(), AccountError::Deleted);
    assert_eq!(count(&pool).await, 0);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac4_patch_changes_only_the_sent_field(pool: PgPool) {
    let state = setup(&pool);
    let t = token("uid-1");
    let ok = call_bearer(&state, "PATCH", "/me", &t, Some(r#"{"currency":"USD"}"#)).await;
    assert_eq!(ok.status, StatusCode::OK);
    assert_contract("/me", "patch", &ok);
    assert_eq!(ok.body["currency"], "USD");
    assert_eq!(ok.body["language"], "en");
    for bad in ["{}", r#"{"language":"fr"}"#] {
        let r = call_bearer(&state, "PATCH", "/me", &t, Some(bad)).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST);
        assert_eq!(r.body["code"], "validation_failed");
        assert_contract("/me", "patch", &r);
    }
    let row: (String, String, bool) =
        sqlx::query_as("SELECT language, currency, notifications_enabled FROM users")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(row, ("en".into(), "USD".into(), false));
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac4_update_preferences_is_scoped_to_the_user_id(pool: PgPool) {
    let store = PgAccountStore::new(pool.clone(), T);
    let p = ProviderProfile::default();
    let a = store
        .provision("uid-a", &marker_key().marker("uid-a"), &p)
        .await
        .unwrap();
    let b = store
        .provision("uid-b", &marker_key().marker("uid-b"), &p)
        .await
        .unwrap();
    let patch = PreferencesPatch {
        language: Some("es".into()),
        notifications_enabled: Some(true),
        ..Default::default()
    };
    let updated = store.update_preferences(a.id, &patch).await.unwrap();
    assert_eq!(updated.language, "es");
    assert!(updated.notifications_enabled);
    let other = store
        .update_preferences(b.id, &PreferencesPatch::default())
        .await
        .unwrap();
    assert_eq!(other.language, "en");
    assert!(!other.notifications_enabled);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac2_update_of_a_deleted_row_is_deleted(pool: PgPool) {
    let store = PgAccountStore::new(pool.clone(), T);
    let user = store
        .provision(
            "uid-gone",
            &marker_key().marker("uid-gone"),
            &ProviderProfile::default(),
        )
        .await
        .unwrap();
    sqlx::query("DELETE FROM users WHERE firebase_uid = 'uid-gone'")
        .execute(&pool)
        .await
        .unwrap();
    let patch = PreferencesPatch {
        currency: Some("USD".into()),
        ..Default::default()
    };
    assert_eq!(
        store.update_preferences(user.id, &patch).await.unwrap_err(),
        AccountError::Deleted
    );
    assert_eq!(count(&pool).await, 0);
}
