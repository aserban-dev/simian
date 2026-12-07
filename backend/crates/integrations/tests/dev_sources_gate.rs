//! Story 11-5 AC-2 (FR-62.AC-2, FR-65.AC-2): no public build enables `dev-sources`.
//!
//! Public builds are `simian-api` and `simian-seed` with default features, the deploy
//! Dockerfiles (`deploy/**/Dockerfile*`) and the deploy workflows
//! (`.github/workflows/deploy*.yml`). The test fails naming the offender when:
//! - `cargo tree` of either binary, with default features, resolves `dev-sources` on any
//!   package (each package's resolved feature list, `--format '{f};{p}'`: a forward
//!   `cargo tree -e features` does not show the features the root package enables);
//! - a workspace manifest lists `dev-sources` in `default`, or enables it in a non-optional
//!   dependency declaration;
//! - a deploy Dockerfile or workflow names `dev-sources` or `--all-features`.

use std::path::{Path, PathBuf};
use std::process::Command;

const FEATURE: &str = "dev-sources";
const PUBLIC_PACKAGES: [&str; 2] = ["simian-api", "simian-seed"];

fn backend_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn repo_root() -> PathBuf {
    backend_dir().join("..")
}

// ---- checkers (pure, unit-tested below) ----

/// Offences in the `cargo tree --format '{f};{p}'` output of a public package: every
/// package whose resolved feature list (before the first `;`) contains the feature.
fn tree_offences(package: &str, tree: &str) -> Vec<String> {
    let mut out: Vec<String> = tree
        .lines()
        .filter_map(|l| l.split_once(';'))
        .filter(|(features, _)| features.split(',').any(|f| f.trim() == FEATURE))
        .map(|(_, pkg)| {
            let name = pkg.split_whitespace().next().unwrap_or(pkg);
            format!("{package}: {name} resolves feature {FEATURE}")
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Offences in one Cargo manifest: `dev-sources` in a `default` feature list, or in a
/// dependency declaration that is not `optional = true`.
fn manifest_offences(name: &str, text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut section = String::new();
    // A `[dependencies.<x>]` table: (first line, names the feature, optional).
    let mut dep_table: Option<(usize, bool, bool)> = None;
    let mut in_default = false;
    let flush = |table: &mut Option<(usize, bool, bool)>, out: &mut Vec<String>| {
        if let Some((line, names, optional)) = table.take()
            && names
            && !optional
        {
            out.push(format!(
                "{name}:{line}: non-optional dependency enables {FEATURE}"
            ));
        }
    };
    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.starts_with('[') && !in_default {
            flush(&mut dep_table, &mut out);
            section = line
                .trim_matches(|c| c == '[' || c == ']')
                .trim()
                .to_owned();
            if is_dependency_table(&section) {
                dep_table = Some((line_no, false, false));
            }
            continue;
        }
        let names_feature = line.contains(FEATURE);
        if section == "features" {
            if line
                .split_once('=')
                .is_some_and(|(key, _)| key.trim() == "default")
            {
                in_default = true;
            }
            if in_default && names_feature {
                out.push(format!("{name}:{line_no}: {FEATURE} in default features"));
            }
            if in_default && line.contains(']') {
                in_default = false;
            }
        } else if let Some(table) = dep_table.as_mut() {
            table.1 |= names_feature;
            table.2 |= is_optional(line);
        } else if is_dependency_section(&section) && names_feature && !is_optional(line) {
            out.push(format!(
                "{name}:{line_no}: non-optional dependency enables {FEATURE}"
            ));
        }
    }
    flush(&mut dep_table, &mut out);
    out
}

fn is_dependency_section(section: &str) -> bool {
    section.ends_with("dependencies")
}

fn is_dependency_table(section: &str) -> bool {
    section.contains("dependencies.")
}

fn is_optional(line: &str) -> bool {
    line.replace(' ', "").contains("optional=true")
}

/// Offences in a deploy Dockerfile or workflow: any line naming the feature or
/// `--all-features`.
fn build_file_offences(name: &str, text: &str) -> Vec<String> {
    text.lines()
        .enumerate()
        .filter(|(_, l)| l.contains(FEATURE) || l.contains("all-features"))
        .map(|(i, l)| format!("{name}:{}: {}", i + 1, l.trim()))
        .collect()
}

// ---- inputs ----

fn cargo_tree(package: &str) -> String {
    let manifest = backend_dir().join("Cargo.toml");
    let output = Command::new(env!("CARGO"))
        .args(["tree", "--offline", "--locked", "-p", package])
        .args([
            "-e",
            "normal,build",
            "--prefix",
            "none",
            "--format",
            "{f};{p}",
        ])
        .arg("--manifest-path")
        .arg(&manifest)
        .output()
        .expect("cargo tree runs");
    assert!(
        output.status.success(),
        "cargo tree -p {package} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("cargo tree output is UTF-8")
}

fn workspace_manifests() -> Vec<PathBuf> {
    let backend = backend_dir();
    let mut out = vec![backend.join("Cargo.toml")];
    let crates = std::fs::read_dir(backend.join("crates")).expect("crates/ is readable");
    for entry in crates {
        let manifest = entry.expect("crates/ entry").path().join("Cargo.toml");
        if manifest.is_file() {
            out.push(manifest);
        }
    }
    out.sort();
    out
}

/// Files under `dir` (recursively) whose name satisfies `keep`.
fn files_named(dir: &Path, keep: &dyn Fn(&str) -> bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            files_named(&path, keep, out);
        } else if path.file_name().and_then(|n| n.to_str()).is_some_and(keep) {
            out.push(path);
        }
    }
}

fn public_build_files() -> Vec<PathBuf> {
    let root = repo_root();
    let mut out = Vec::new();
    files_named(
        &root.join("deploy"),
        &|n| n.starts_with("Dockerfile"),
        &mut out,
    );
    files_named(
        &root.join(".github/workflows"),
        &|n| n.starts_with("deploy") && (n.ends_with(".yml") || n.ends_with(".yaml")),
        &mut out,
    );
    out.sort();
    out
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

// ---- the gate ----

#[test]
fn story_11_5_ac2_public_packages_resolve_without_dev_sources() {
    let offences: Vec<String> = PUBLIC_PACKAGES
        .iter()
        .flat_map(|p| tree_offences(p, &cargo_tree(p)))
        .collect();
    assert!(
        offences.is_empty(),
        "public build enables {FEATURE}: {offences:#?}"
    );
}

#[test]
fn story_11_5_ac2_no_manifest_enables_dev_sources_by_default() {
    let manifests = workspace_manifests();
    assert!(manifests.len() >= 6, "workspace and crate manifests found");
    let offences: Vec<String> = manifests
        .iter()
        .flat_map(|m| manifest_offences(&m.display().to_string(), &read(m)))
        .collect();
    assert!(
        offences.is_empty(),
        "manifest enables {FEATURE}: {offences:#?}"
    );
}

#[test]
fn story_11_5_ac2_deploy_builds_never_pass_dev_sources() {
    let files = public_build_files();
    let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
    assert!(
        names.iter().any(|n| n.contains("Dockerfile")),
        "a deploy Dockerfile is checked: {names:?}"
    );
    assert!(
        names.iter().any(|n| n.contains("workflows")),
        "a deploy workflow is checked: {names:?}"
    );
    let offences: Vec<String> = files
        .iter()
        .flat_map(|f| build_file_offences(&f.display().to_string(), &read(f)))
        .collect();
    assert!(
        offences.is_empty(),
        "public build enables {FEATURE}: {offences:#?}"
    );
}

// ---- the checkers on bad inputs ----

#[test]
fn story_11_5_ac2_tree_checker_names_a_resolved_feature() {
    // The worktree path may itself contain the feature name; only the feature list counts.
    let tree = ";simian-api v0.1.0 (/w/story__11-5-dev-sources/backend/crates/api)\n\
                default,dev-sources;simian-integrations v0.1.0 (/w/crates/integrations)\n\
                dev-sources;simian-domain v0.1.0 (/w/crates/domain)\n\
                dev-sources;simian-domain v0.1.0 (/w/crates/domain) (*)\n\
                dev-sources-extra;other v1.0.0\n";
    let off = tree_offences("simian-api", tree);
    assert_eq!(
        off,
        vec![
            "simian-api: simian-domain resolves feature dev-sources",
            "simian-api: simian-integrations resolves feature dev-sources",
        ]
    );
    let clean = ";simian-api v0.1.0 (/w/story__11-5-dev-sources/backend/crates/api)\n";
    assert!(tree_offences("simian-api", clean).is_empty());
}

#[test]
fn story_11_5_ac2_manifest_checker_names_default_and_dependency_offences() {
    let inline_default = "[features]\ndefault = [\"dev-sources\"]\ndev-sources = []\n";
    assert_eq!(manifest_offences("a", inline_default).len(), 1);

    let multiline_default =
        "[features]\ndefault = [\n  \"x\",\n  \"simian-integrations/dev-sources\",\n]\n";
    let off = manifest_offences("b", multiline_default);
    assert_eq!(off, vec![format!("b:4: {FEATURE} in default features")]);

    // A feature whose name merely starts with `default` is not the default list.
    let prefixed = "[features]\ndefault-tls = [\"dev-sources\"]\ndefault = []\n";
    assert!(manifest_offences("p", prefixed).is_empty());

    let dep = "[dependencies]\nsimian-integrations = { workspace = true, features = [\"dev-sources\"] }\n";
    assert_eq!(manifest_offences("c", dep).len(), 1);

    let target_dep = "[target.'cfg(unix)'.dependencies]\n\
                      simian-integrations = { path = \"x\", features = [\"dev-sources\"] }\n";
    assert_eq!(manifest_offences("d", target_dep).len(), 1);

    let table_dep = "[dependencies.simian-integrations]\nworkspace = true\n\
                     features = [\"dev-sources\"]\n\n[features]\n";
    assert_eq!(manifest_offences("e", table_dep).len(), 1);

    let workspace_dep = "[workspace.dependencies]\n\
                         simian-integrations = { path = \"x\", features = [\"dev-sources\"] }\n";
    assert_eq!(manifest_offences("f", workspace_dep).len(), 1);

    // Allowed: an opt-in feature, an optional dependency, a comment.
    let fine = "[features]\ndefault = []\ndev-sources = [\"simian-integrations/dev-sources\"]\n\
                [dependencies]\n# dev-sources is opt-in\n\
                x = { path = \"x\", optional = true, features = [\"dev-sources\"] }\n\
                [dependencies.y]\noptional = true\nfeatures = [\"dev-sources\"]\n";
    assert!(
        manifest_offences("g", fine).is_empty(),
        "{:?}",
        manifest_offences("g", fine)
    );
}

#[test]
fn story_11_5_ac2_build_file_checker_names_feature_flags() {
    let docker = "RUN cargo build --release --locked --bin simian-api --features dev-sources\n";
    assert_eq!(
        build_file_offences("Dockerfile", docker),
        vec![
            "Dockerfile:1: RUN cargo build --release --locked --bin simian-api --features dev-sources"
        ]
    );
    let all = "steps:\n  - run: cargo build --all-features\n";
    assert_eq!(build_file_offences("deploy.yml", all).len(), 1);
    let scoped = "  - run: cargo build -F simian-integrations/dev-sources\n";
    assert_eq!(build_file_offences("deploy.yml", scoped).len(), 1);
    assert!(
        build_file_offences("Dockerfile", "RUN cargo build --release --bin simian-api\n")
            .is_empty()
    );
}
