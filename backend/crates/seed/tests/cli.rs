//! Story 1-5: the `simian-seed` command line (spec I/O matrix). No database is needed:
//! the failure cases stop before any row is written.

use std::process::{Command, Output};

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

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn ac1_no_or_unknown_arguments_print_usage_and_exit_2() {
    for args in [
        &[][..],
        &["seed"],
        &["seed", "--fixture", "extra"],
        &["load"],
    ] {
        let out = run(args, &[]);
        assert_eq!(out.status.code(), Some(2), "args {args:?}");
        assert!(stderr(&out).contains("usage: simian-seed seed --fixture | --generate"));
    }
}

#[test]
fn ac2_missing_database_url_exits_1_naming_the_variable() {
    let out = run(&["seed", "--fixture"], &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("SIMIAN_DATABASE_URL"));
    assert!(out.stdout.is_empty());
}

#[test]
fn ac2_invalid_timeout_exits_1_naming_the_variable() {
    let out = run(
        &["seed", "--fixture"],
        &[
            ("SIMIAN_DATABASE_URL", "postgres://seed@127.0.0.1:1/simian"),
            ("SIMIAN_DB_TIMEOUT_MS", "abc"),
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("SIMIAN_DB_TIMEOUT_MS"));
}

#[test]
fn ac2_unreachable_database_exits_1_with_a_code_and_no_url() {
    let url = "postgres://seed@127.0.0.1:1/simian";
    let out = run(
        &["seed", "--fixture"],
        &[
            ("SIMIAN_DATABASE_URL", url),
            ("SIMIAN_DB_TIMEOUT_MS", "200"),
        ],
    );
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(
        err.contains("simian-seed: error db_timeout")
            || err.contains("simian-seed: error db_unavailable"),
        "{err}"
    );
    assert!(!err.contains(url) && !err.contains("127.0.0.1"));
    assert!(out.stdout.is_empty());
}

#[test]
fn story_2_2_ac1_flags_set_rejects_unknown_keys_and_bad_values_before_any_db_call() {
    for (key, value, code) in [
        ("foo.bar", "true", "flag_unknown"),
        ("maps.enabled", "1", "flag_invalid"),
        ("maps.enabled", "nope", "flag_invalid"),
        ("ratelimit.user_burst", "31", "flag_invalid"),
    ] {
        let out = run(&["flags", "set", key, value], &[]);
        assert_eq!(out.status.code(), Some(1), "{key} {value}");
        assert!(stderr(&out).contains(code), "{key} {value}");
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn story_2_2_ac1_flags_set_with_a_valid_value_needs_the_database_url() {
    let out = run(&["flags", "set", "maps.enabled", "false"], &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("SIMIAN_DATABASE_URL"));
}

#[test]
fn story_2_2_ac1_flags_usage() {
    for args in [
        &["flags"][..],
        &["flags", "set", "maps.enabled"],
        &["flags", "get", "a", "b"],
    ] {
        let out = run(args, &[]);
        assert_eq!(out.status.code(), Some(2), "args {args:?}");
        assert!(stderr(&out).contains("simian-seed flags set <key> <json-value>"));
    }
}

#[test]
fn story_11_1_generate_without_database_url_exits_1_naming_the_variable() {
    let out = run(&["seed", "--generate"], &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("SIMIAN_DATABASE_URL"));
    assert!(out.stdout.is_empty());
}
