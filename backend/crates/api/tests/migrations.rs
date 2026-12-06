//! AC-3: forward-only numbered migrations, applied once under the advisory lock.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

fn migration_files() -> Vec<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations");
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("migrations dir")
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort();
    names
}

/// `NNNN_name.sql` with a lowercase snake_case name; returns the number.
fn version_of(name: &str) -> Option<u32> {
    let stem = name.strip_suffix(".sql")?;
    let (num, label) = stem.split_once('_')?;
    let valid_num = num.len() == 4 && num.bytes().all(|b| b.is_ascii_digit());
    let valid_label = !label.is_empty()
        && !label.contains('.')
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if valid_num && valid_label {
        num.parse().ok()
    } else {
        None
    }
}

#[test]
fn ac3_migration_files_are_numbered_forward_only() {
    let names = migration_files();
    assert!(!names.is_empty());
    let mut seen = BTreeSet::new();
    let mut last = 0;
    for name in &names {
        assert!(
            !name.ends_with(".down.sql") && !name.ends_with(".up.sql"),
            "{name}: reversible migrations are not allowed"
        );
        let v = version_of(name).unwrap_or_else(|| panic!("{name}: expected NNNN_name.sql"));
        assert!(seen.insert(v), "{name}: duplicate number {v}");
        assert!(v > last, "{name}: numbers must increase");
        last = v;
    }
}

#[test]
fn ac3_naming_rule_rejects_bad_names() {
    assert_eq!(version_of("0001_baseline.sql"), Some(1));
    for bad in [
        "0001_baseline.down.sql",
        "0001_baseline.up.sql",
        "1_baseline.sql",
        "0001-baseline.sql",
        "0001_.sql",
        "0001_Baseline.sql",
        "baseline.sql",
    ] {
        assert_eq!(version_of(bad), None, "{bad}");
    }
}

/// Needs PostgreSQL in `DATABASE_URL` (C-B1). `sqlx::test` gives a fresh, unmigrated
/// database, so both pools race to apply every version for real.
#[sqlx::test(migrations = false)]
async fn ac3_concurrent_migrations_apply_each_version_once(
    opts: PgPoolOptions,
    connect: PgConnectOptions,
) {
    let a = opts.clone().connect_with(connect.clone()).await.unwrap();
    let b = opts.connect_with(connect).await.unwrap();
    let limit = Duration::from_secs(60);
    let (ra, rb) = tokio::join!(
        simian_store::migrate(&a, limit),
        simian_store::migrate(&b, limit)
    );
    ra.expect("first migrate");
    rb.expect("second migrate");
    let rows: Vec<(i64, i64, bool)> = sqlx::query_as(
        "SELECT version, count(*), bool_and(success) FROM _sqlx_migrations GROUP BY version",
    )
    .fetch_all(&a)
    .await
    .expect("read _sqlx_migrations");
    let expected: BTreeSet<i64> = simian_store::MIGRATOR.iter().map(|m| m.version).collect();
    let applied: BTreeSet<i64> = rows.iter().map(|(v, _, _)| *v).collect();
    assert_eq!(applied, expected);
    assert!(rows.iter().all(|(_, n, ok)| *n == 1 && *ok), "{rows:?}");
    // Close both pools so `sqlx::test` can drop its database.
    a.close().await;
    b.close().await;
}

/// Needs PostgreSQL in `DATABASE_URL` (C-B1). The startup path (`prepare`, as run by
/// `main`) applies every pending migration to a fresh database before serving.
#[sqlx::test(migrations = false)]
async fn ac3_startup_applies_pending_migrations(_opts: PgPoolOptions, connect: PgConnectOptions) {
    use sqlx::ConnectOptions;
    let url = connect.to_url_lossy().to_string();
    let config = simian_api::config::Config::from_lookup(|key| {
        (key == "SIMIAN_DATABASE_URL").then(|| url.clone())
    })
    .expect("config");
    let state = simian_api::prepare(&config).await.expect("startup");
    let applied: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM _sqlx_migrations WHERE success ORDER BY version")
            .fetch_all(&state.pool)
            .await
            .expect("read _sqlx_migrations");
    let expected: Vec<i64> = simian_store::MIGRATOR.iter().map(|m| m.version).collect();
    assert_eq!(applied, expected);
    state.pool.close().await;
}
