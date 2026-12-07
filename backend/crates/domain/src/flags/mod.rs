//! The flag key catalogue and its rules (AD-15, ADR 0040). Two families, each complete by
//! construction: the client switches served by `GET /config`, and one server switch
//! `systems.<system>.enabled` per [`System`] variant. Limit keys can only lower limits.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::systems::System;

/// The client switch keys of `GET /config`; each is a JSON path in `ClientConfig`.
pub const CLIENT_SWITCHES: [&str; 10] = [
    "auth.enabled",
    "auth.providers.google",
    "auth.providers.facebook",
    "auth.providers.apple",
    "maps.enabled",
    "push.enabled",
    "tips.enabled",
    "reviews.write_enabled",
    "images.enabled",
    "integrity.enabled",
];

/// The limit keys and their AD-14 defaults, which are also their maximums.
pub const LIMITS: [(&str, i64); 4] = [
    ("ratelimit.user_per_minute", 120),
    ("ratelimit.user_burst", 30),
    ("ratelimit.orders_per_minute", 10),
    ("ratelimit.reviews_per_minute", 10),
];

/// What a key holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlagKind {
    /// A boolean switch; on when no row exists.
    Switch,
    /// An integer in `1..=max`; `max` (the default) when no row exists.
    Limit { max: i64 },
}

/// Why a flag value was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FlagError {
    #[error("unknown flag key")]
    Unknown,
    #[error("invalid flag value")]
    Invalid,
}

impl FlagError {
    pub fn code(self) -> &'static str {
        match self {
            FlagError::Unknown => "flag_unknown",
            FlagError::Invalid => "flag_invalid",
        }
    }
}

/// The kind of a known key, or `None` for a key outside the catalogue.
pub fn kind(key: &str) -> Option<FlagKind> {
    if CLIENT_SWITCHES.contains(&key) || System::ALL.iter().any(|s| s.switch_key() == key) {
        return Some(FlagKind::Switch);
    }
    LIMITS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, max)| FlagKind::Limit { max: *max })
}

/// Every key of the catalogue.
pub fn keys() -> Vec<String> {
    CLIENT_SWITCHES
        .iter()
        .map(|k| k.to_string())
        .chain(System::ALL.iter().map(|s| s.switch_key()))
        .chain(LIMITS.iter().map(|(k, _)| k.to_string()))
        .collect()
}

/// Accepts a value only if the key is known and the value fits its kind. A limit must be
/// an integer in `1..=default`, so it can only lower the limit (AC-4).
pub fn validate(key: &str, value: &Value) -> Result<(), FlagError> {
    match kind(key).ok_or(FlagError::Unknown)? {
        FlagKind::Switch if value.is_boolean() => Ok(()),
        FlagKind::Limit { max } if value.as_i64().is_some_and(|v| (1..=max).contains(&v)) => Ok(()),
        _ => Err(FlagError::Invalid),
    }
}

/// A validated snapshot of the `flags` table.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Flags {
    values: BTreeMap<String, Value>,
}

impl Flags {
    /// Keeps the valid rows; returns the snapshot and how many rows were dropped.
    pub fn from_rows(rows: impl IntoIterator<Item = (String, Value)>) -> (Flags, usize) {
        let mut values = BTreeMap::new();
        let mut dropped = 0;
        for (key, value) in rows {
            if validate(&key, &value).is_ok() {
                values.insert(key, value);
            } else {
                dropped += 1;
            }
        }
        (Flags { values }, dropped)
    }

    /// A switch's value; `true` when no row exists. Unknown keys are `false`.
    pub fn switch(&self, key: &str) -> bool {
        match kind(key) {
            Some(FlagKind::Switch) => self
                .values
                .get(key)
                .and_then(Value::as_bool)
                .unwrap_or(true),
            _ => false,
        }
    }

    /// A limit's value, never above its default. `None` for a key that is not a limit.
    pub fn limit(&self, key: &str) -> Option<i64> {
        match kind(key)? {
            FlagKind::Limit { max } => Some(
                self.values
                    .get(key)
                    .and_then(Value::as_i64)
                    .map_or(max, |v| v.min(max)),
            ),
            FlagKind::Switch => None,
        }
    }
}

/// The `System` names of the rows of `docs/source-register.md` whose Status is
/// `Approved …`. Only the `## External systems` table counts, its columns are found by
/// header name, and cells are read as the guard reads them (`*` and backticks stripped,
/// case-insensitive). An empty or missing register approves nothing (fail-closed, AD-21).
pub fn approved_systems(register: &str) -> BTreeSet<String> {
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
    let mut columns: Option<(usize, usize)> = None;
    let mut approved = BTreeSet::new();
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
        let Some((system_at, status_at)) = columns else {
            let find = |name: &str| row.iter().position(|c| c.eq_ignore_ascii_case(name));
            columns = find("System").zip(find("Status"));
            continue;
        };
        let (Some(system), Some(status)) = (row.get(system_at), row.get(status_at)) else {
            continue;
        };
        let status = status.to_ascii_lowercase();
        if !system.is_empty() && (status == "approved" || status.starts_with("approved ")) {
            approved.insert(system.clone());
        }
    }
    approved
}

/// The client switches after approval (AD-21): a key is on only when its flag is on and
/// every register row its adapters name is approved. A key missing from `rows_by_key`
/// is off (fail-closed); a key mapped to no rows (no external system) is never forced.
pub fn client_switches(
    flags: &Flags,
    rows_by_key: &BTreeMap<String, Vec<String>>,
    approved: &BTreeSet<String>,
) -> BTreeMap<&'static str, bool> {
    CLIENT_SWITCHES
        .iter()
        .map(|key| {
            let allowed = rows_approved(key, rows_by_key, approved);
            (*key, allowed && flags.switch(key))
        })
        .collect()
}

/// Whether every register row mapped to client key `key` is approved; `false` for a key
/// missing from `rows_by_key` (fail-closed). The approval half of [`client_switches`].
pub fn rows_approved(
    key: &str,
    rows_by_key: &BTreeMap<String, Vec<String>>,
    approved: &BTreeSet<String>,
) -> bool {
    rows_by_key
        .get(key)
        .is_some_and(|rows| rows.iter().all(|r| approved.contains(r)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn story_2_2_ac2_every_system_variant_has_an_enabled_key() {
        let keys = keys();
        for s in System::ALL {
            let key = format!("systems.{}.enabled", s.name());
            assert!(keys.contains(&key), "{key} missing from the catalogue");
            assert_eq!(kind(&key), Some(FlagKind::Switch));
        }
    }

    #[test]
    fn story_2_2_ac1_validate_accepts_known_keys_with_fitting_values() {
        assert_eq!(validate("maps.enabled", &json!(false)), Ok(()));
        assert_eq!(validate("systems.fcm.enabled", &json!(true)), Ok(()));
        assert_eq!(validate("ratelimit.user_burst", &json!(5)), Ok(()));
        assert_eq!(validate("foo.bar", &json!(true)), Err(FlagError::Unknown));
        assert_eq!(validate("maps.enabled", &json!(1)), Err(FlagError::Invalid));
        assert_eq!(
            validate("maps.enabled", &json!("x")),
            Err(FlagError::Invalid)
        );
    }

    #[test]
    fn story_2_2_ac4_limits_can_only_be_lowered() {
        assert_eq!(validate("ratelimit.user_burst", &json!(30)), Ok(()));
        assert_eq!(
            validate("ratelimit.user_burst", &json!(31)),
            Err(FlagError::Invalid)
        );
        assert_eq!(
            validate("ratelimit.user_burst", &json!(0)),
            Err(FlagError::Invalid)
        );
        assert_eq!(
            validate("ratelimit.user_burst", &json!(2.5)),
            Err(FlagError::Invalid)
        );
        let (flags, _) = Flags::from_rows([]);
        for (key, max) in LIMITS {
            assert_eq!(flags.limit(key), Some(max));
        }
    }

    #[test]
    fn story_2_2_ac1_defaults_and_bad_rows() {
        let (flags, dropped) = Flags::from_rows([
            ("maps.enabled".to_string(), json!(false)),
            ("push.enabled".to_string(), json!("x")),
            ("ratelimit.user_burst".to_string(), json!(99)),
            ("ratelimit.orders_per_minute".to_string(), json!(3)),
            ("foo".to_string(), json!(true)),
        ]);
        assert_eq!(dropped, 3);
        assert!(!flags.switch("maps.enabled"));
        assert!(flags.switch("push.enabled"));
        assert!(flags.switch("systems.fcm.enabled"));
        assert!(!flags.switch("foo"));
        assert_eq!(flags.limit("ratelimit.user_burst"), Some(30));
        assert_eq!(flags.limit("ratelimit.orders_per_minute"), Some(3));
    }

    const REGISTER: &str = "\
# Source register
| Status | Meaning |
|---|---|
| `Approved YYYY-MM-DD` | The owner approved it |
## External systems
| Domain | System | Status | Purpose |
|---|---|---|---|
| fcm.googleapis.com | fcm | Approved 2026-12-01 | push |
| maps.googleapis.com | google_maps_sdk | Proposed | maps |
| firebase.googleapis.com | `firebase` | `approved 2026-12-01` | core |
| x.example | retired_one | Retired 2026-12-01 | old |
## Notes
| x | y | Approved 2026-01-01 |
";

    #[test]
    fn story_2_2_ac3_register_parser_reads_only_approved_system_rows() {
        let approved = approved_systems(REGISTER);
        assert_eq!(
            approved,
            BTreeSet::from(["fcm".to_string(), "firebase".to_string()])
        );
        assert!(approved_systems("").is_empty());
    }

    #[test]
    fn story_2_2_ac3_unapproved_or_unmapped_keys_are_forced_false() {
        let rows: BTreeMap<String, Vec<String>> = BTreeMap::from([
            ("push.enabled".into(), vec!["firebase".into(), "fcm".into()]),
            ("maps.enabled".into(), vec!["google_maps_sdk".into()]),
            ("reviews.write_enabled".into(), vec![]),
        ]);
        let approved = approved_systems(REGISTER);
        let (on, _) = Flags::from_rows([]);
        let s = client_switches(&on, &rows, &approved);
        assert!(s["push.enabled"]);
        assert!(!s["maps.enabled"], "row not approved");
        assert!(s["reviews.write_enabled"], "no external system");
        assert!(!s["auth.enabled"], "not mapped: fail-closed");
        let (off, _) = Flags::from_rows([("push.enabled".to_string(), json!(false))]);
        assert!(!client_switches(&off, &rows, &approved)["push.enabled"]);
    }
}
