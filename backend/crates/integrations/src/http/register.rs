//! The `(system, domain, status)` rows of `docs/source-register.md`, embedded by
//! `build.rs` (S-1, ADR 0043 item 1). Cells are read as `approved_systems` in
//! `simian_domain::flags` reads them: only the `## External systems` table, columns
//! found by header name, `*` and backticks stripped.

use std::sync::OnceLock;

/// The register text as it was at build time (empty outside the repository).
const EMBEDDED: &str = include_str!(concat!(env!("OUT_DIR"), "/source-register.md"));

/// One row of the external-systems table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub system: String,
    /// Lower-cased, no scheme and no `www.`.
    pub domain: String,
    pub status: String,
}

impl Row {
    /// Status `Approved` or `Approved YYYY-MM-DD`, case-insensitive.
    pub fn approved(&self) -> bool {
        let status = self.status.to_ascii_lowercase();
        status == "approved" || status.starts_with("approved ")
    }
}

/// Parses the rows; rows without a `System` or `Domain` cell are skipped.
pub fn parse(register: &str) -> Vec<Row> {
    fn cells(line: &str) -> Vec<String> {
        line.trim_matches('|')
            .split('|')
            .map(|c| {
                c.trim()
                    .trim_matches(|ch| ch == '`' || ch == '*')
                    .trim()
                    .to_owned()
            })
            .collect()
    }
    let mut in_section = false;
    let mut columns: Option<(usize, usize, usize)> = None;
    let mut rows = Vec::new();
    for line in register.lines() {
        let line = line.trim();
        if line.starts_with("## ") {
            in_section = line == "## External systems";
            columns = None;
            continue;
        }
        if !in_section || !line.starts_with('|') {
            continue;
        }
        let row = cells(line);
        let Some((system_at, domain_at, status_at)) = columns else {
            let find = |name: &str| row.iter().position(|c| c.eq_ignore_ascii_case(name));
            columns = match (find("System"), find("Domain"), find("Status")) {
                (Some(s), Some(d), Some(st)) => Some((s, d, st)),
                _ => None,
            };
            continue;
        };
        let (Some(system), Some(domain), Some(status)) =
            (row.get(system_at), row.get(domain_at), row.get(status_at))
        else {
            continue;
        };
        if system.is_empty() || domain.is_empty() || domain.chars().all(|c| c == '-') {
            continue;
        }
        rows.push(Row {
            system: system.clone(),
            domain: domain.to_ascii_lowercase(),
            status: status.clone(),
        });
    }
    rows
}

/// The embedded register's rows, parsed once.
pub fn embedded() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| parse(EMBEDDED))
}

/// The row named by `system`, if any.
pub fn find<'a>(rows: &'a [Row], system: &str) -> Option<&'a Row> {
    rows.iter().find(|r| r.system == system)
}
