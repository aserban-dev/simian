//! Story 2-4 QA tests by Eufrosina (QA): which holds and blocks the runner announces
//! (AC-3; the log lines themselves are in `qa_systems_logs.rs`), uncached reads of state
//! written by another process (AC-2), and that nothing but `simian-seed systems unblock`
//! clears a block (AC-4). DB-backed tests use `#[sqlx::test]` and need `DATABASE_URL`; the
//! source scan needs no database.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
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

fn runner(pool: &PgPool) -> Runner {
    Runner::new(pool.clone(), T, HashMap::new(), Arc::new(|| 1.0))
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac3_short_and_expired_long_holds_are_not_announced(pool: PgPool) {
    let s = state(&pool);
    s.hold(System::Openverse, Duration::from_secs(10), false)
        .await
        .unwrap();
    s.hold(System::Pixabay, Duration::from_secs(120), true)
        .await
        .unwrap();
    sqlx::query(
        "UPDATE system_holds SET hold_until = now() - interval '1 second' WHERE system = 'pixabay'",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(runner(&pool).announce_once().await.unwrap(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac3_a_short_hold_that_turns_long_is_announced_once(pool: PgPool) {
    let s = state(&pool);
    let r = runner(&pool);
    s.hold(System::Fcm, Duration::from_secs(10), false)
        .await
        .unwrap();
    assert_eq!(r.announce_once().await.unwrap(), 0);
    s.hold(System::Fcm, Duration::from_secs(120), true)
        .await
        .unwrap();
    assert_eq!(r.announce_once().await.unwrap(), 1);
    // A later short upsert inside the same hold neither clears `long` nor re-announces.
    s.hold(System::Fcm, Duration::from_secs(5), false)
        .await
        .unwrap();
    assert_eq!(r.announce_once().await.unwrap(), 0);
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac3_a_new_block_after_unblock_is_announced_again(pool: PgPool) {
    let s = state(&pool);
    let r = runner(&pool);
    s.block(System::Fcm, BlockReason::Http403).await.unwrap();
    assert_eq!(r.announce_once().await.unwrap(), 1);
    // Blocking again while blocked is the same block: no second announcement.
    s.block(System::Fcm, BlockReason::ThrottleRepeated)
        .await
        .unwrap();
    assert_eq!(r.announce_once().await.unwrap(), 0);
    assert!(
        simian_store::systems::unblock(&pool, T, "fcm")
            .await
            .unwrap()
    );
    s.block(System::Fcm, BlockReason::CredentialRejected)
        .await
        .unwrap();
    assert_eq!(r.announce_once().await.unwrap(), 1);
}

// ---- AC-2: block and hold are read uncached ----

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac2_state_written_by_another_process_is_seen_on_the_next_read(pool: PgPool) {
    let s = state(&pool);
    assert_eq!(s.status(System::Fcm).await.unwrap().blocked, None);
    sqlx::query("INSERT INTO system_blocks (system, reason_code) VALUES ('fcm', 'http_403')")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO system_holds (system, hold_until) VALUES ('fcm', now() + interval '90 seconds')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let st = s.status(System::Fcm).await.unwrap();
    assert_eq!(st.blocked, Some(BlockReason::Http403));
    assert!(st.hold_remaining.unwrap() > Duration::from_secs(80));
    for sql in ["DELETE FROM system_blocks", "DELETE FROM system_holds"] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let st = s.status(System::Fcm).await.unwrap();
    assert_eq!(st.blocked, None);
    assert_eq!(st.hold_remaining, None);
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac2_unknown_reason_codes_are_rejected_by_the_table(pool: PgPool) {
    let r = sqlx::query("INSERT INTO system_blocks (system, reason_code) VALUES ('fcm', 'other')")
        .execute(&pool)
        .await;
    assert!(r.is_err());
}

// ---- AC-4: only `simian-seed systems unblock` clears a block ----

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac4_runner_passes_and_new_holds_never_clear_a_block(pool: PgPool) {
    let s = state(&pool);
    s.block(System::Fcm, BlockReason::ThrottleRepeated)
        .await
        .unwrap();
    sqlx::query("UPDATE system_blocks SET since = now() - interval '30 days'")
        .execute(&pool)
        .await
        .unwrap();
    let r = runner(&pool);
    r.run_once().await.unwrap();
    r.reap_once().await.unwrap();
    r.announce_once().await.unwrap();
    s.hold(System::Fcm, Duration::from_secs(1), false)
        .await
        .unwrap();
    s.record_throttle_event(System::Fcm).await.unwrap();
    assert_eq!(
        s.status(System::Fcm).await.unwrap().blocked,
        Some(BlockReason::ThrottleRepeated)
    );
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            walk(&p, out);
        } else if matches!(p.extension().and_then(|e| e.to_str()), Some("rs" | "sql")) {
            out.push(p);
        }
    }
}

#[test]
fn story_2_4_ac4_only_the_seed_unblock_removes_a_block() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for sub in [
        "crates/domain/src",
        "crates/store/src",
        "crates/integrations/src",
        "crates/api/src",
        "crates/seed/src",
        "migrations",
    ] {
        walk(&root.join(sub), &mut files);
    }
    let mut deleters = Vec::new();
    let mut unblock_callers = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap().to_lowercase();
        let squashed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let rel = f
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if squashed.contains("delete from system_blocks")
            || squashed.contains("truncate system_blocks")
            || squashed.contains("truncate table system_blocks")
            || squashed.contains("drop table system_blocks")
        {
            deleters.push(rel.clone());
        }
        if text.contains("systems::unblock(") {
            unblock_callers.push(rel);
        }
    }
    assert_eq!(
        deleters,
        vec!["crates/store/src/systems/mod.rs".to_string()]
    );
    assert!(!unblock_callers.is_empty());
    for c in &unblock_callers {
        assert!(
            c.starts_with("crates/seed/src/"),
            "{c} calls systems::unblock"
        );
    }
}

// ---- AC-1/AC-2 with C-B2: one owning store module for the system tables ----

#[test]
fn story_2_4_ac2_system_tables_are_owned_only_by_store_systems() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for sub in [
        "crates/domain/src",
        "crates/store/src",
        "crates/integrations/src",
        "crates/api/src",
        "crates/seed/src",
    ] {
        walk(&root.join(sub), &mut files);
    }
    let mut owners = std::collections::BTreeMap::<&str, Vec<String>>::new();
    for f in &files {
        let text = std::fs::read_to_string(f).unwrap().to_lowercase();
        let rel = f
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        for table in ["system_holds", "system_blocks", "system_throttle_events"] {
            if text.contains(table) {
                owners.entry(table).or_default().push(rel.clone());
            }
        }
    }
    for table in ["system_holds", "system_blocks", "system_throttle_events"] {
        let files = owners.get(table).cloned().unwrap_or_default();
        assert!(!files.is_empty(), "{table} is never queried");
        for f in &files {
            assert!(
                f.starts_with("crates/store/src/systems/"),
                "{table} is named in {f}; C-B2 gives it one owner, store::systems"
            );
        }
    }
}
