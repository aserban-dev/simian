//! AC-1: workspace crates depend only in the allowed directions (AD-1, AD-2).

use std::collections::BTreeMap;
use std::process::Command;

use serde_json::Value;

/// crate -> workspace crates it may depend on.
const ALLOWED: [(&str, &[&str]); 5] = [
    ("simian-domain", &[]),
    ("simian-store", &["simian-domain"]),
    ("simian-integrations", &["simian-domain"]),
    (
        "simian-api",
        &["simian-domain", "simian-store", "simian-integrations"],
    ),
    (
        "simian-seed",
        &["simian-domain", "simian-store", "simian-integrations"],
    ),
];

type Graph = BTreeMap<String, Vec<String>>;

/// Returns one message per forbidden edge or unknown workspace crate.
fn violations(graph: &Graph) -> Vec<String> {
    let rules: BTreeMap<&str, &[&str]> = ALLOWED.into_iter().collect();
    let mut out = Vec::new();
    for (krate, deps) in graph {
        let Some(allowed) = rules.get(krate.as_str()) else {
            out.push(format!("{krate} has no direction rule"));
            continue;
        };
        for dep in deps.iter().filter(|d| graph.contains_key(*d)) {
            if !allowed.contains(&dep.as_str()) {
                out.push(format!("{krate} must not depend on {dep}"));
            }
        }
    }
    out
}

/// Workspace crates and all their dependencies (any kind) from `cargo metadata`.
fn workspace_graph() -> Graph {
    let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.toml");
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .args(["--manifest-path", manifest])
        .output()
        .expect("cargo metadata runs");
    assert!(output.status.success(), "cargo metadata failed");
    let meta: Value = serde_json::from_slice(&output.stdout).expect("metadata is JSON");
    meta["packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .map(|p| {
            let deps = p["dependencies"]
                .as_array()
                .expect("dependencies array")
                .iter()
                .map(|d| d["name"].as_str().expect("dep name").to_owned())
                .collect();
            (p["name"].as_str().expect("name").to_owned(), deps)
        })
        .collect()
}

fn graph(edges: &[(&str, &[&str])]) -> Graph {
    edges
        .iter()
        .map(|(k, deps)| (k.to_string(), deps.iter().map(|d| d.to_string()).collect()))
        .collect()
}

fn real_shape() -> Vec<(&'static str, &'static [&'static str])> {
    ALLOWED.to_vec()
}

#[test]
fn ac1_real_workspace_graph_has_no_violations() {
    let g = workspace_graph();
    assert_eq!(g.len(), ALLOWED.len(), "workspace crates: {:?}", g.keys());
    assert_eq!(violations(&g), Vec::<String>::new());
}

#[test]
fn ac1_reports_domain_depending_on_store() {
    let mut edges = real_shape();
    edges[0] = ("simian-domain", &["simian-store"]);
    assert_eq!(
        violations(&graph(&edges)),
        vec!["simian-domain must not depend on simian-store"]
    );
}

#[test]
fn ac1_reports_api_depending_on_seed() {
    let mut edges = real_shape();
    edges[3] = (
        "simian-api",
        &["simian-domain", "simian-store", "simian-seed"],
    );
    assert_eq!(
        violations(&graph(&edges)),
        vec!["simian-api must not depend on simian-seed"]
    );
}

#[test]
fn ac1_reports_crate_without_rule() {
    let mut edges = real_shape();
    edges.push(("simian-extra", &[]));
    assert_eq!(
        violations(&graph(&edges)),
        vec!["simian-extra has no direction rule"]
    );
}
