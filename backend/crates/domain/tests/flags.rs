//! Story 2-2 edge cases for the flag catalogue (AD-15, AD-21), through the public API of
//! `simian_domain::flags`. Test names carry the criterion they cover (T-1). No I/O.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use simian_domain::flags::{
    CLIENT_SWITCHES, FlagError, FlagKind, Flags, LIMITS, approved_systems, client_switches, keys,
    kind, validate,
};
use simian_domain::systems::System;

fn rows(pairs: &[(&str, Value)]) -> Vec<(String, Value)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.clone()))
        .collect()
}

// ---- AC-1: only valid rows reach the snapshot; flag errors have stable codes ----

#[test]
fn story_2_2_ac1_flag_error_codes_are_stable() {
    assert_eq!(FlagError::Unknown.code(), "flag_unknown");
    assert_eq!(FlagError::Invalid.code(), "flag_invalid");
}

#[test]
fn story_2_2_ac1_every_catalogue_key_fits_the_flags_table_key_check() {
    // migrations/0004_flags.sql: CHECK (key ~ '^[a-z0-9_]+(\.[a-z0-9_]+)+$')
    fn fits(key: &str) -> bool {
        let parts: Vec<&str> = key.split('.').collect();
        parts.len() >= 2
            && parts.iter().all(|p| {
                !p.is_empty()
                    && p.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            })
    }
    for key in keys() {
        assert!(fits(&key), "{key} would be refused by the table CHECK");
    }
}

#[test]
fn story_2_2_ac1_switches_refuse_null_strings_numbers_and_objects() {
    for value in [
        json!(null),
        json!("false"),
        json!(0),
        json!([true]),
        json!({"v": true}),
    ] {
        assert_eq!(
            validate("push.enabled", &value),
            Err(FlagError::Invalid),
            "{value}"
        );
        assert_eq!(
            validate("systems.fcm.enabled", &value),
            Err(FlagError::Invalid),
            "{value}"
        );
    }
}

#[test]
fn story_2_2_ac1_unknown_keys_are_refused_whatever_the_value() {
    for key in [
        "",
        "maps",
        "maps.enabled.extra",
        "MAPS.ENABLED",
        "systems.unknown.enabled",
        "systems.fcm",
        "ratelimit.global_per_minute",
    ] {
        assert_eq!(kind(key), None, "{key}");
        assert_eq!(
            validate(key, &json!(true)),
            Err(FlagError::Unknown),
            "{key}"
        );
    }
}

#[test]
fn story_2_2_ac1_empty_table_gives_every_default() {
    let (flags, dropped) = Flags::from_rows([]);
    assert_eq!(dropped, 0);
    assert_eq!(flags, Flags::default());
    for key in CLIENT_SWITCHES {
        assert!(flags.switch(key), "{key} defaults on");
    }
    for s in System::ALL {
        assert!(flags.switch(&s.switch_key()), "{} defaults on", s.name());
    }
}

#[test]
fn story_2_2_ac1_a_system_switch_turns_off_only_its_own_system() {
    let (flags, dropped) = Flags::from_rows(rows(&[("systems.pixabay.enabled", json!(false))]));
    assert_eq!(dropped, 0);
    for s in System::ALL {
        assert_eq!(
            flags.switch(&s.switch_key()),
            *s != System::Pixabay,
            "{}",
            s.name()
        );
    }
    for key in CLIENT_SWITCHES {
        assert!(flags.switch(key), "{key} is unaffected");
    }
}

// ---- AC-2: one systems.<system>.enabled per System variant ----

#[test]
fn story_2_2_ac2_catalogue_keys_are_unique_and_the_families_are_disjoint() {
    let all = keys();
    let unique: BTreeSet<&String> = all.iter().collect();
    assert_eq!(unique.len(), all.len(), "duplicate key in the catalogue");
    assert_eq!(
        all.len(),
        CLIENT_SWITCHES.len() + System::ALL.len() + LIMITS.len()
    );
    for s in System::ALL {
        let key = s.switch_key();
        assert_eq!(key, format!("systems.{}.enabled", s.name()));
        assert!(!CLIENT_SWITCHES.contains(&key.as_str()), "{key}");
        assert!(LIMITS.iter().all(|(k, _)| *k != key), "{key}");
    }
}

#[test]
fn story_2_2_ac2_system_keys_are_server_only() {
    for key in CLIENT_SWITCHES.iter().chain(LIMITS.iter().map(|(k, _)| k)) {
        assert!(!key.starts_with("systems."), "{key} is a client key");
    }
}

// ---- AC-3: register approval forces client keys false ----

#[test]
fn story_2_2_ac3_register_columns_are_found_by_header_name_in_any_order() {
    let register = "\
## External systems
| Status | Purpose | System |
|---|---|---|
| **Approved 2026-12-01** | push | fcm |
| Approved | maps | google_maps_sdk |
| Approvedish | x | lookalike |
| Proposed | y | proposed_one |
|  Approved 2026-12-01 |  | |
";
    assert_eq!(
        approved_systems(register),
        BTreeSet::from(["fcm".to_owned(), "google_maps_sdk".to_owned()])
    );
}

#[test]
fn story_2_2_ac3_register_without_the_section_or_header_approves_nothing() {
    let no_section = "\
## Other
| System | Status |
|---|---|
| fcm | Approved 2026-12-01 |
";
    assert!(approved_systems(no_section).is_empty());
    let no_status_column = "\
## External systems
| System | Purpose |
|---|---|
| fcm | Approved 2026-12-01 |
";
    assert!(approved_systems(no_status_column).is_empty());
}

#[test]
fn story_2_2_ac3_one_unapproved_row_among_many_forces_the_key_false() {
    let mapping: BTreeMap<String, Vec<String>> = BTreeMap::from([(
        "push.enabled".to_owned(),
        vec!["firebase".to_owned(), "fcm".to_owned()],
    )]);
    let (flags, _) = Flags::from_rows([]);
    let only_firebase = BTreeSet::from(["firebase".to_owned()]);
    assert!(!client_switches(&flags, &mapping, &only_firebase)["push.enabled"]);
    let both = BTreeSet::from(["firebase".to_owned(), "fcm".to_owned()]);
    assert!(client_switches(&flags, &mapping, &both)["push.enabled"]);
}

#[test]
fn story_2_2_ac3_empty_mapping_forces_every_client_key_false() {
    let (flags, _) = Flags::from_rows([]);
    let approved: BTreeSet<String> = ["firebase", "fcm"].map(String::from).into();
    let switches = client_switches(&flags, &BTreeMap::new(), &approved);
    assert_eq!(
        switches.keys().copied().collect::<BTreeSet<_>>(),
        BTreeSet::from(CLIENT_SWITCHES)
    );
    assert!(switches.values().all(|on| !on), "fail-closed");
}

#[test]
fn story_2_2_ac3_approval_never_turns_on_a_key_the_owner_switched_off() {
    let mapping: BTreeMap<String, Vec<String>> = CLIENT_SWITCHES
        .iter()
        .map(|k| ((*k).to_owned(), Vec::new()))
        .collect();
    let off: Vec<(String, Value)> = CLIENT_SWITCHES
        .iter()
        .map(|k| ((*k).to_owned(), json!(false)))
        .collect();
    let (flags, dropped) = Flags::from_rows(off);
    assert_eq!(dropped, 0);
    let switches = client_switches(&flags, &mapping, &BTreeSet::new());
    assert!(switches.values().all(|on| !on));
}

// ---- AC-4: limit keys can only lower limits ----

#[test]
fn story_2_2_ac4_every_limit_accepts_one_to_its_default_and_nothing_else() {
    for (key, max) in LIMITS {
        assert_eq!(kind(key), Some(FlagKind::Limit { max }));
        assert_eq!(validate(key, &json!(1)), Ok(()), "{key}");
        assert_eq!(validate(key, &json!(max)), Ok(()), "{key}");
        for bad in [
            json!(max + 1),
            json!(0),
            json!(-1),
            json!(i64::MAX),
            json!(u64::MAX),
            json!(1.5),
            json!(f64::from(max as i32)),
            json!("5"),
            json!(true),
            json!(null),
        ] {
            assert_eq!(validate(key, &bad), Err(FlagError::Invalid), "{key} {bad}");
        }
    }
}

#[test]
fn story_2_2_ac4_a_lowered_limit_is_served_and_a_raise_is_dropped() {
    let (flags, dropped) = Flags::from_rows(rows(&[
        ("ratelimit.user_per_minute", json!(60)),
        ("ratelimit.orders_per_minute", json!(11)),
        ("ratelimit.reviews_per_minute", json!(-3)),
    ]));
    assert_eq!(dropped, 2);
    assert_eq!(flags.limit("ratelimit.user_per_minute"), Some(60));
    assert_eq!(flags.limit("ratelimit.orders_per_minute"), Some(10));
    assert_eq!(flags.limit("ratelimit.reviews_per_minute"), Some(10));
    assert_eq!(flags.limit("ratelimit.user_burst"), Some(30));
}

#[test]
fn story_2_2_ac4_limit_is_none_for_switches_and_unknown_keys() {
    let (flags, _) = Flags::from_rows([]);
    assert_eq!(flags.limit("maps.enabled"), None);
    assert_eq!(flags.limit("systems.fcm.enabled"), None);
    assert_eq!(flags.limit("ratelimit.unknown"), None);
    assert!(
        !flags.switch("ratelimit.user_burst"),
        "a limit is not a switch"
    );
}
