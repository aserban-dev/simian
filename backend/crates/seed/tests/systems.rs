//! Story 2-4 AC-4: `simian-seed systems unblock` clears a block (`#[sqlx::test]`, needs
//! `DATABASE_URL`).

use std::time::Duration;

use simian_store::PgPool;

const T: Duration = Duration::from_secs(5);

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac4_unblock_deletes_only_that_block(pool: PgPool) {
    sqlx::query("INSERT INTO system_blocks (system, reason_code) VALUES ('fcm', 'http_403'), ('pixabay', 'http_451')")
        .execute(&pool)
        .await
        .unwrap();
    assert!(
        simian_seed::systems::unblock(&pool, T, "fcm")
            .await
            .unwrap()
    );
    assert!(
        !simian_seed::systems::unblock(&pool, T, "fcm")
            .await
            .unwrap()
    );
    let left: Vec<String> = sqlx::query_scalar("SELECT system FROM system_blocks")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(left, vec!["pixabay".to_string()]);
}
