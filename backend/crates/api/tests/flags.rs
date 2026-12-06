//! Story 2-2 AC-1: the API's `flags` cache follows the table at each reload. DB tests use
//! `#[sqlx::test]` (C-B1) and need `DATABASE_URL`.

use std::time::Duration;

use serde_json::json;
use simian_api::config::flags::{FlagsCache, reload_once};
use simian_store::PgPool;

const TIMEOUT: Duration = Duration::from_secs(5);

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_2_ac1_reload_picks_up_a_changed_row_and_drops_invalid_ones(pool: PgPool) {
    let cache = FlagsCache::default();
    reload_once(&pool, TIMEOUT, &cache).await.unwrap();
    assert!(cache.snapshot().switch("maps.enabled"));

    simian_store::flags::set(&pool, TIMEOUT, "maps.enabled", &json!(false))
        .await
        .unwrap();
    simian_store::flags::set(&pool, TIMEOUT, "push.enabled", &json!("not a bool"))
        .await
        .unwrap();
    reload_once(&pool, TIMEOUT, &cache).await.unwrap();
    let flags = cache.snapshot();
    assert!(!flags.switch("maps.enabled"));
    assert!(
        flags.switch("push.enabled"),
        "an invalid row keeps the default"
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_2_ac1_a_failed_reload_keeps_the_previous_snapshot(pool: PgPool) {
    simian_store::flags::set(&pool, TIMEOUT, "maps.enabled", &json!(false))
        .await
        .unwrap();
    let cache = FlagsCache::default();
    reload_once(&pool, TIMEOUT, &cache).await.unwrap();
    pool.close().await;
    assert!(reload_once(&pool, TIMEOUT, &cache).await.is_err());
    assert!(!cache.snapshot().switch("maps.enabled"));
}
