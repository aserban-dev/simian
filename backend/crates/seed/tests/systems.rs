//! Story 2-4 AC-4: `simian-seed systems unblock` clears a block (`#[sqlx::test]`, needs
//! `DATABASE_URL`).

use std::process::{Command, Output};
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

// ---- QA additions (Eufrosina (QA)): the `systems unblock` command line ----

fn run(args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_simian-seed"));
    cmd.args(args)
        .env_remove("SIMIAN_DATABASE_URL")
        .env_remove("SIMIAN_DB_TIMEOUT_MS");
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.output().expect("run simian-seed")
}

/// The URL of the per-test database: `DATABASE_URL` with its database name replaced.
fn test_db_url(db: &str) -> String {
    let base = std::env::var("DATABASE_URL").expect("DATABASE_URL");
    let (head, query) = match base.split_once('?') {
        Some((h, q)) => (h.to_string(), format!("?{q}")),
        None => (base.clone(), String::new()),
    };
    let scheme_end = head.find("://").map_or(0, |i| i + 3);
    let path_start = head[scheme_end..]
        .find('/')
        .map_or(head.len(), |i| scheme_end + i);
    format!("{}/{db}{query}", &head[..path_start])
}

#[test]
fn story_2_4_ac4_systems_unblock_usage_errors_exit_2() {
    for args in [
        &["systems"][..],
        &["systems", "unblock"],
        &["systems", "unblock", "fcm", "extra"],
        &["systems", "clear", "fcm"],
        &["systems", "block", "fcm"],
    ] {
        let out = run(args, &[]);
        assert_eq!(out.status.code(), Some(2), "args {args:?}");
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("simian-seed systems unblock <system>")
        );
    }
}

#[test]
fn story_2_4_ac4_unblock_of_an_unknown_system_exits_1_before_any_db_call() {
    // Unreachable on purpose: the name is refused before the database is used.
    let url = format!("{}://seed@127.0.0.1:1/simian", "postgres");
    let out = run(
        &["systems", "unblock", "nope"],
        &[
            ("SIMIAN_DATABASE_URL", url.as_str()),
            ("SIMIAN_DB_TIMEOUT_MS", "200"),
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("simian-seed: error system_unknown"), "{err}");
    assert!(!err.contains("127.0.0.1"));
    assert!(out.stdout.is_empty());
}

#[sqlx::test(migrations = "../../migrations")]
async fn story_2_4_ac4_cli_unblock_clears_the_block_and_reports_it(pool: PgPool) {
    sqlx::query(
        "INSERT INTO system_blocks (system, reason_code) VALUES ('fcm', 'throttle_repeated')",
    )
    .execute(&pool)
    .await
    .unwrap();
    let db: String = sqlx::query_scalar("SELECT current_database()")
        .fetch_one(&pool)
        .await
        .unwrap();
    let url = test_db_url(&db);
    // A generous DB timeout: the whole suite shares one server, and a slow connect under
    // load must not read as a failed unblock.
    let env = [
        ("SIMIAN_DATABASE_URL", url.as_str()),
        ("SIMIAN_DB_TIMEOUT_MS", "30000"),
    ];

    let out = run(&["systems", "unblock", "fcm"], &env);
    assert_eq!(out.status.code(), Some(0), "{:?}", out);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "system unblocked fcm"
    );
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM system_blocks")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0);

    let out = run(&["systems", "unblock", "fcm"], &env);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "system not blocked fcm"
    );
}
