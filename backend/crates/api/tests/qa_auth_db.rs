//! Story 4-2 QA over PostgreSQL (AD-5, FR-5, NFR-P1): the advisory lock serialises
//! provisioning with a deletion, concurrent first HTTP calls make one row, the `users`
//! table holds only NFR-P1 columns, and startup wires `AuthUser` from `SIMIAN_*`.
//! Needs `DATABASE_URL` (`#[sqlx::test]`, C-B1).

mod support;

use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use simian_domain::account::{AccountError, AccountStore, ProviderProfile};
use simian_store::PgPool;
use simian_store::users::PgAccountStore;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use support::auth::*;

const T: Duration = Duration::from_secs(5);

async fn count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM users")
        .fetch_one(pool)
        .await
        .unwrap()
}

fn lock_key(marker: &[u8; 32]) -> i64 {
    i64::from_be_bytes(marker[..8].try_into().unwrap())
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac3_provision_waits_for_the_marker_lock_and_sees_a_deletion(pool: PgPool) {
    let uid = "uid-racing-delete";
    let marker = marker_key().marker(uid);
    // A deletion in flight: it holds the marker's advisory lock.
    let mut deletion = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(lock_key(&marker))
        .execute(&mut *deletion)
        .await
        .unwrap();

    let store = PgAccountStore::new(pool.clone(), T);
    let provision = tokio::spawn(async move {
        store
            .provision(uid, &marker, &ProviderProfile::default())
            .await
    });
    // Wait (by observation, not by time) until provisioning is queued on the lock.
    let mut waiting = 0i64;
    for _ in 0..10_000 {
        waiting = sqlx::query_scalar(
            "SELECT count(*) FROM pg_locks WHERE locktype = 'advisory' AND NOT granted \
             AND database = (SELECT oid FROM pg_database WHERE datname = current_database())",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        if waiting == 1 {
            break;
        }
        tokio::task::yield_now().await;
    }
    assert_eq!(
        waiting, 1,
        "provision must block on the marker's advisory lock"
    );

    sqlx::query("INSERT INTO deletion_markers (marker) VALUES ($1)")
        .bind(marker.to_vec())
        .execute(&mut *deletion)
        .await
        .unwrap();
    deletion.commit().await.unwrap();

    assert_eq!(provision.await.unwrap().unwrap_err(), AccountError::Deleted);
    assert_eq!(count(&pool).await, 0);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac3_concurrent_first_http_calls_leave_one_row(pool: PgPool) {
    let accounts = Arc::new(PgAccountStore::new(pool.clone(), T));
    let state = state(pool.clone(), auth(source(), accounts));
    let t = token("uid-burst");
    let calls = (0..8).map(|_| {
        let (state, t) = (state.clone(), t.clone());
        tokio::spawn(async move { call_bearer(&state, "GET", "/me", &t, None).await })
    });
    let mut bodies = Vec::new();
    for c in calls {
        let r = c.await.unwrap();
        assert_eq!(r.status, StatusCode::OK);
        assert_contract("/me", "get", &r);
        bodies.push(r.body);
    }
    assert!(bodies.windows(2).all(|w| w[0] == w[1]));
    assert_eq!(count(&pool).await, 1);
}

#[sqlx::test(migrator = "simian_store::MIGRATOR")]
async fn story_4_2_ac4_users_table_holds_only_nfr_p1_columns(pool: PgPool) {
    let mut cols: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = 'users'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    cols.sort();
    let mut allowed = vec![
        "avatar_url",
        "created_at",
        "currency",
        "display_name",
        "email",
        "firebase_uid",
        "id",
        "language",
        "notifications_enabled",
    ];
    allowed.sort();
    assert_eq!(cols, allowed);
    let mut marker_cols: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
         WHERE table_schema = current_schema() AND table_name = 'deletion_markers'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    marker_cols.sort();
    assert_eq!(
        marker_cols,
        ["deleted_at", "marker"],
        "no UID kept after deletion"
    );
}

fn config(url: &str, with_auth: bool) -> simian_api::config::Config {
    let key = "cd".repeat(32);
    simian_api::config::Config::from_lookup(|k| match k {
        "SIMIAN_DATABASE_URL" => Some(url.to_owned()),
        "SIMIAN_FIREBASE_PROJECT_ID" if with_auth => Some(PROJECT.to_owned()),
        "SIMIAN_MARKER_KEY" if with_auth => Some(key.clone()),
        _ => None,
    })
    .expect("config")
}

#[sqlx::test(migrations = false)]
async fn story_4_2_ac1_startup_wires_auth_from_simian_variables(
    _opts: PgPoolOptions,
    connect: PgConnectOptions,
) {
    use sqlx::ConnectOptions;
    let url = connect.to_url_lossy().to_string();

    let on = simian_api::prepare_with(&config(&url, true), Some(source()))
        .await
        .expect("startup");
    let on = simian_api::AppState {
        auth: simian_api::auth::Auth {
            clock: Arc::new(|| NOW),
            ..on.auth
        },
        ..on
    };
    let r = call_bearer(&on, "GET", "/me", &token("uid-wired"), None).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_contract("/me", "get", &r);
    assert_eq!(count(&on.pool).await, 1);

    // Without the auth variables the extractor fails closed.
    let off = simian_api::prepare_with(&config(&url, false), Some(source()))
        .await
        .expect("startup");
    let off = simian_api::AppState {
        auth: simian_api::auth::Auth {
            clock: Arc::new(|| NOW),
            ..off.auth
        },
        ..off
    };
    assert_unauthenticated(&call_bearer(&off, "GET", "/me", &token("uid-other"), None).await);
    assert_eq!(count(&off.pool).await, 1);
    on.pool.close().await;
    off.pool.close().await;
}
