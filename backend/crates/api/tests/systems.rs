//! Story 2-4: holds, throttle events, blocks and the runner's one-time announcements,
//! against PostgreSQL (`#[sqlx::test]`, needs `DATABASE_URL`).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use simian_api::jobs::Runner;
use simian_domain::systems::{BlockReason, System, SystemState};
use simian_store::PgPool;
use simian_store::systems::PgSystemState;

const T: Duration = Duration::from_secs(5);

fn state(pool: &PgPool) -> PgSystemState {
    PgSystemState::new(pool.clone(), T)
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac1_hold_keeps_the_later_end_and_is_read_back(pool: PgPool) {
    let s = state(&pool);
    assert_eq!(s.status(System::Fcm).await.unwrap().hold_remaining, None);
    let left = s
        .hold(System::Fcm, Duration::from_secs(120), true)
        .await
        .unwrap();
    assert!(left > Duration::from_secs(110) && left <= Duration::from_secs(120));
    // A shorter request never shortens the hold.
    let left = s
        .hold(System::Fcm, Duration::from_secs(5), false)
        .await
        .unwrap();
    assert!(left > Duration::from_secs(110));
    let st = s.status(System::Fcm).await.unwrap();
    assert!(st.hold_remaining.unwrap() > Duration::from_secs(110));
    assert_eq!(st.blocked, None);
    // Other systems are unaffected.
    assert_eq!(
        s.status(System::Pixabay).await.unwrap().hold_remaining,
        None
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac1_an_expired_hold_starts_a_new_hold(pool: PgPool) {
    let s = state(&pool);
    s.hold(System::Fcm, Duration::from_secs(120), true)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE system_holds SET hold_until = now() - interval '1 second', announced_at = now()",
    )
    .execute(&pool)
    .await
    .unwrap();
    let left = s
        .hold(System::Fcm, Duration::from_secs(10), false)
        .await
        .unwrap();
    assert!(left <= Duration::from_secs(10));
    let (long, announced): (bool, bool) =
        sqlx::query_as("SELECT long_hold, announced_at IS NOT NULL FROM system_holds")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(!long && !announced);
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac2_throttle_events_count_in_the_window_and_block_is_read(pool: PgPool) {
    let s = state(&pool);
    sqlx::query("INSERT INTO system_throttle_events (system, at) VALUES ('fcm', now() - interval '11 minutes')")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(s.record_throttle_event(System::Fcm).await.unwrap(), 1);
    assert_eq!(s.record_throttle_event(System::Fcm).await.unwrap(), 2);
    assert_eq!(s.record_throttle_event(System::Pixabay).await.unwrap(), 1);
    s.block(System::Fcm, BlockReason::ThrottleRepeated)
        .await
        .unwrap();
    // A second block keeps the first reason.
    s.block(System::Fcm, BlockReason::Http403).await.unwrap();
    assert_eq!(
        s.status(System::Fcm).await.unwrap().blocked,
        Some(BlockReason::ThrottleRepeated)
    );
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac3_runner_announces_each_block_and_long_hold_once(pool: PgPool) {
    let s = state(&pool);
    s.block(System::Fcm, BlockReason::Http451).await.unwrap();
    s.hold(System::Pixabay, Duration::from_secs(120), true)
        .await
        .unwrap();
    s.hold(System::Openverse, Duration::from_secs(10), false)
        .await
        .unwrap();
    let runner = Runner::new(pool.clone(), T, HashMap::new(), Arc::new(|| 1.0));
    assert_eq!(runner.announce_once().await.unwrap(), 2);
    assert_eq!(runner.announce_once().await.unwrap(), 0);
}
