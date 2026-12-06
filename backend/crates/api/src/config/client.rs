//! Public `GET /config` (AD-15, AD-21, ADR 0040, ADR 0045): the client switches and
//! limits, with every switch whose adapters' register rows are not all `Approved`
//! forced `false`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use axum::Json;
use axum::extract::State;
use serde_json::{Map, Value};
use simian_domain::flags::{self, Flags};

use crate::AppState;

const REGISTER: &str = include_str!(concat!(env!("OUT_DIR"), "/source-register.md"));
const INTEGRATIONS: &str = include_str!(concat!(env!("OUT_DIR"), "/client-integrations.yaml"));

/// Register rows (by `System` name) that are `Approved` in the embedded register.
pub static APPROVED: LazyLock<BTreeSet<String>> =
    LazyLock::new(|| flags::approved_systems(REGISTER));

/// Client key → register rows, from the embedded `contract/client-integrations.yaml`.
/// Empty when the file is missing or invalid, which forces every key off.
pub static ROWS_BY_KEY: LazyLock<BTreeMap<String, Vec<String>>> =
    LazyLock::new(|| rows_by_key(INTEGRATIONS).unwrap_or_default());

/// Resolves `keys: {key: [adapter]}` through `adapters: {adapter: [row]}`. `None` when
/// the text is not that shape or a key names an unknown adapter.
pub fn rows_by_key(yaml: &str) -> Option<BTreeMap<String, Vec<String>>> {
    let doc: Value = serde_yaml_ng::from_str(yaml).ok()?;
    let adapters = doc.get("adapters")?.as_object()?;
    let mut out = BTreeMap::new();
    for (key, names) in doc.get("keys")?.as_object()? {
        let mut rows = Vec::new();
        for name in names.as_array()? {
            for row in adapters.get(name.as_str()?)?.as_array()? {
                rows.push(row.as_str()?.to_owned());
            }
        }
        out.insert(key.clone(), rows);
    }
    Some(out)
}

/// The `ClientConfig` body for a snapshot, given the mapping and the approved rows.
pub fn client_config(
    flags: &Flags,
    rows_by_key: &BTreeMap<String, Vec<String>>,
    approved: &BTreeSet<String>,
) -> Value {
    let mut root = Map::new();
    for (key, on) in flags::client_switches(flags, rows_by_key, approved) {
        let mut node = &mut root;
        let mut parts = key.split('.').peekable();
        while let Some(part) = parts.next() {
            if parts.peek().is_none() {
                node.insert(part.to_owned(), Value::Bool(on));
            } else {
                // Client keys never prefix one another, so this is always an object.
                node = match node
                    .entry(part)
                    .or_insert_with(|| Value::Object(Map::new()))
                    .as_object_mut()
                {
                    Some(child) => child,
                    None => break,
                };
            }
        }
    }
    let limits: Map<String, Value> = flags::LIMITS
        .iter()
        .filter_map(|(key, _)| {
            let name = key.strip_prefix("ratelimit.")?;
            Some((name.to_owned(), Value::from(flags.limit(key)?)))
        })
        .collect();
    root.insert("ratelimit".to_owned(), Value::Object(limits));
    Value::Object(root)
}

/// `GET /config`.
pub async fn get_config(State(state): State<AppState>) -> Json<Value> {
    Json(client_config(
        &state.flags.snapshot(),
        &ROWS_BY_KEY,
        &APPROVED,
    ))
}
