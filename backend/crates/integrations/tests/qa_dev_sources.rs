//! Story 11-5 AC-1 (FR-62.AC-2, AD-16), QA additions to the developer's unit tests and
//! `dev_sources_gate.rs`: the three dev sources (`dummyjson`, `fakestoreapi`,
//! `lorem_picsum`) compile only under the `dev-sources` cargo feature.
//!
//! - Outside `integrations/src/image_sources/dev/`, every source line that names a dev
//!   system variant or the dev module sits under a `#[cfg(feature = "dev-sources")]`
//!   attribute (checked within the three lines above it).
//! - Without the feature the library has no dev variant; with it, the variants and the
//!   adapter module are reachable from outside the crate.
//! - The opt-in path works: `simian-seed --features dev-sources` resolves the feature on
//!   `simian-integrations` and `simian-domain`.
//!
//! No network, no database (T-3).

use std::path::{Path, PathBuf};
use std::process::Command;

use simian_domain::systems::System;

const FEATURE: &str = "dev-sources";
const GATE: &str = r#"#[cfg(feature = "dev-sources")]"#;
const DEV_NAMES: [&str; 3] = ["dummyjson", "fakestoreapi", "lorem_picsum"];
const DEV_IDENTS: [&str; 4] = [
    "Dummyjson",
    "Fakestoreapi",
    "LoremPicsum",
    "image_sources::dev",
];
const DEV_MODULE: &str = "pub mod dev;";

fn backend_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// ---- AC-1: every reference outside the dev module is behind the feature ----

/// Offences in one source file: a non-comment line naming a dev identifier with no
/// `#[cfg(feature = "dev-sources")]` on it or on one of the three lines above it.
fn ungated_references(name: &str, text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        let line = raw.trim();
        // The module declaration counts only as a whole line, not inside a string literal.
        let names_dev = line == DEV_MODULE || DEV_IDENTS.iter().any(|id| line.contains(id));
        if line.starts_with("//") || !names_dev {
            continue;
        }
        let gated = lines[i.saturating_sub(3)..=i]
            .iter()
            .any(|l| l.contains(GATE));
        if !gated {
            out.push(format!("{name}:{}: {line}", i + 1));
        }
    }
    out
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn story_11_5_ac1_dev_identifiers_outside_the_dev_module_are_feature_gated() {
    let crates = backend_dir().join("crates");
    let mut files = Vec::new();
    for entry in std::fs::read_dir(&crates).expect("crates/ is readable") {
        rust_files(&entry.expect("crate entry").path().join("src"), &mut files);
    }
    let dev_dir = crates.join("integrations/src/image_sources/dev");
    files.retain(|f| !f.starts_with(&dev_dir));
    files.sort();
    assert!(files.len() > 20, "crate sources found: {}", files.len());

    let offences: Vec<String> = files
        .iter()
        .flat_map(|f| {
            let text = std::fs::read_to_string(f).expect("source is readable");
            ungated_references(&f.display().to_string(), &text)
        })
        .collect();
    assert!(
        offences.is_empty(),
        "dev source named outside #[cfg(feature = \"{FEATURE}\")]: {offences:#?}"
    );
}

#[test]
fn story_11_5_ac1_gate_checker_flags_an_ungated_reference() {
    let ungated = "fn f() {\n    let s = System::Dummyjson;\n}\n";
    assert_eq!(
        ungated_references("a.rs", ungated),
        vec!["a.rs:2: let s = System::Dummyjson;"]
    );
    let module = "pub mod openverse;\npub mod dev;\n";
    assert_eq!(ungated_references("m.rs", module).len(), 1);
    let far = format!("{GATE}\n#[test]\nfn t() {{\n    let a = 1;\n    System::LoremPicsum;\n}}\n");
    assert_eq!(ungated_references("f.rs", &far).len(), 1);

    let gated = format!("{GATE}\npub mod dev;\n    {GATE}\n    System::Fakestoreapi => x,\n");
    assert!(ungated_references("g.rs", &gated).is_empty());
    let in_fn = format!("{GATE}\n#[test]\nfn t() {{\n    for s in [System::Dummyjson] {{}}\n}}\n");
    assert!(ungated_references("h.rs", &in_fn).is_empty());
    let comment = "/// Dummyjson is dev-only.\n// image_sources::dev\n";
    assert!(ungated_references("c.rs", comment).is_empty());
}

#[cfg(not(feature = "dev-sources"))]
#[test]
fn story_11_5_ac1_default_build_has_no_dev_system() {
    for name in DEV_NAMES {
        assert_eq!(
            System::parse(name),
            None,
            "{name} compiled without {FEATURE}"
        );
        assert!(
            System::ALL.iter().all(|s| s.name() != name),
            "{name} in System::ALL without {FEATURE}"
        );
    }
}

#[cfg(feature = "dev-sources")]
#[test]
fn story_11_5_ac1_feature_build_exposes_the_dev_systems_and_adapters() {
    for name in DEV_NAMES {
        let system = System::parse(name).expect("dev system parses under the feature");
        assert!(System::ALL.contains(&system), "{name} in System::ALL");
    }
    // The adapter module is public API of the crate under the feature.
    use simian_integrations::image_sources::dev;
    assert_eq!(dev::parse_price_minor("9.99"), Some(999));
}

// ---- AC-1: the opt-in path reaches the adapters ----

fn resolved_features(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO"))
        .args(["tree", "--offline", "--locked"])
        .args(args)
        .args([
            "-e",
            "normal,build",
            "--prefix",
            "none",
            "--format",
            "{p};{f}",
        ])
        .arg("--manifest-path")
        .arg(backend_dir().join("Cargo.toml"))
        .output()
        .expect("cargo tree runs");
    assert!(
        output.status.success(),
        "cargo tree {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("cargo tree output is UTF-8")
}

/// Whether the package named `pkg` resolves `FEATURE` in a `{p};{f}` tree.
fn has_feature(tree: &str, pkg: &str) -> bool {
    tree.lines()
        .filter_map(|l| l.rsplit_once(';'))
        .filter(|(p, _)| p.split_whitespace().next() == Some(pkg))
        .any(|(_, f)| f.split(',').any(|x| x.trim() == FEATURE))
}

#[test]
fn story_11_5_ac1_seed_opt_in_enables_dev_sources_down_the_tree() {
    let opted = resolved_features(&["-p", "simian-seed", "--features", FEATURE]);
    for pkg in ["simian-seed", "simian-integrations", "simian-domain"] {
        assert!(
            has_feature(&opted, pkg),
            "{pkg} lacks {FEATURE} when seed opts in"
        );
    }
    let default = resolved_features(&["-p", "simian-seed"]);
    for pkg in ["simian-seed", "simian-integrations", "simian-domain"] {
        assert!(
            !has_feature(&default, pkg),
            "{pkg} has {FEATURE} by default"
        );
    }
}
