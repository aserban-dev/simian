//! AC-5: toolchain and crate versions are pinned, and `backend/CLAUDE.md`
//! records the build, lint and test commands.

use std::fs;
use std::path::PathBuf;

fn backend_file(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

/// Value of `key = "..."` in a TOML-like text, first match only.
fn string_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (k, v) = line.split_once('=')?;
        (k.trim() == key).then(|| v.trim().trim_matches('"').to_owned())
    })
}

/// True for an exact `MAJOR.MINOR.PATCH` release (no channel name, no date).
fn is_exact_release(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

/// Names of the external crates declared in `[workspace.dependencies]`.
fn external_workspace_deps(manifest: &str) -> Vec<String> {
    manifest
        .split("[workspace.dependencies]")
        .nth(1)
        .expect("[workspace.dependencies] table")
        .lines()
        .take_while(|l| !l.trim_start().starts_with('['))
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_owned()))
        .filter(|k| !k.is_empty() && !k.starts_with('#') && !k.starts_with("simian-"))
        .collect()
}

#[test]
fn ac5_toolchain_is_pinned_to_an_exact_release() {
    let toolchain = backend_file("rust-toolchain.toml");
    let channel = string_value(&toolchain, "channel").expect("channel in rust-toolchain.toml");
    assert!(
        is_exact_release(&channel),
        "channel must be an exact release, got {channel:?}"
    );
}

#[test]
fn ac5_exact_release_rule_rejects_floating_channels() {
    for bad in [
        "stable",
        "nightly",
        "1.100",
        "beta-2026-12-01",
        "1.100.x",
        "",
    ] {
        assert!(!is_exact_release(bad), "{bad}");
    }
    assert!(is_exact_release("1.100.1"));
}

#[test]
fn ac5_every_workspace_dependency_is_locked() {
    let manifest = backend_file("Cargo.toml");
    let lock = backend_file("Cargo.lock");
    let deps = external_workspace_deps(&manifest);
    assert!(!deps.is_empty(), "no external workspace dependencies found");
    let missing: Vec<&String> = deps
        .iter()
        .filter(|d| !lock.contains(&format!("name = \"{d}\"\nversion = \"")))
        .collect();
    assert!(missing.is_empty(), "not pinned in Cargo.lock: {missing:?}");
}

#[test]
fn ac5_no_dependency_uses_a_wildcard_version() {
    let manifest = backend_file("Cargo.toml");
    assert!(
        !manifest.contains("\"*\""),
        "wildcard version in Cargo.toml"
    );
}

#[test]
fn ac5_cargo_lock_is_not_ignored() {
    let ignore = backend_file(".gitignore");
    assert!(
        ignore
            .lines()
            .all(|l| !l.trim().trim_start_matches('/').eq("Cargo.lock")),
        "Cargo.lock must be committed"
    );
}

#[test]
fn ac5_claude_md_records_build_lint_and_test_commands() {
    let doc = backend_file("CLAUDE.md");
    for command in [
        "cargo fmt --all --check",
        "cargo clippy --workspace --all-targets -- -D warnings",
        "cargo test --workspace",
    ] {
        assert!(doc.contains(command), "backend/CLAUDE.md lacks `{command}`");
    }
}
