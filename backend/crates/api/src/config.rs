//! Bootstrap configuration, read only from `SIMIAN_*` environment variables, and the
//! runtime switches of the `flags` table (`flags`, `client`; AD-15).

pub mod client;
pub mod flags;

use std::fmt;
use std::net::SocketAddr;
use std::time::Duration;

const DEFAULT_BIND_ADDR: &str = "0.0.0.0:8080";
const DEFAULT_DB_TIMEOUT_MS: u64 = 2000;

#[derive(Clone)]
pub struct Config {
    /// `SIMIAN_DATABASE_URL` (required). Never logged or printed.
    pub database_url: String,
    /// `SIMIAN_BIND_ADDR`, default `0.0.0.0:8080`.
    pub bind_addr: SocketAddr,
    /// `SIMIAN_DB_TIMEOUT_MS`, default 2000: timeout of each DB call (C-8).
    pub db_timeout: Duration,
    /// `SIMIAN_FIREBASE_PROJECT_ID` (optional): the Firebase project whose ID tokens are accepted.
    pub firebase_project_id: Option<String>,
    /// `SIMIAN_MARKER_KEY` (optional secret, hex, at least 32 decoded bytes): keys deletion
    /// markers. Never logged. Without both auth variables, `AuthUser` answers 401.
    pub marker_key: Option<crate::auth::MarkerKey>,
    /// `SIMIAN_GEOCODING_API_KEY` (optional secret, trimmed, blank = unset): the Google
    /// Geocoding server key (story 5-3). Never logged. Without it, address saves are 503.
    pub geocoding_api_key: Option<simian_integrations::geocoding::ApiKey>,
    /// `SIMIAN_FIREBASE_PROJECT_NUMBER` (optional, ASCII digits): the project whose App
    /// Check tokens are accepted (`iss`, `aud`).
    pub firebase_project_number: Option<String>,
    /// `SIMIAN_APPCHECK_APP_IDS` (optional, comma-separated): the Firebase app ids allowed
    /// as App Check `sub`. Without both App Check variables, enforced requests answer 401.
    pub appcheck_app_ids: Vec<String>,
}

/// A config problem; names the variable, never its value.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("missing environment variable {0}")]
    Missing(&'static str),
    #[error("invalid environment variable {0}")]
    Invalid(&'static str),
}

impl ConfigError {
    pub fn code(&self) -> &'static str {
        match self {
            ConfigError::Missing(_) => "config_missing",
            ConfigError::Invalid(_) => "config_invalid",
        }
    }
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let database_url = lookup("SIMIAN_DATABASE_URL")
            .filter(|v| !v.is_empty())
            .ok_or(ConfigError::Missing("SIMIAN_DATABASE_URL"))?;
        let bind_addr = lookup("SIMIAN_BIND_ADDR")
            .unwrap_or_else(|| DEFAULT_BIND_ADDR.to_owned())
            .parse()
            .map_err(|_| ConfigError::Invalid("SIMIAN_BIND_ADDR"))?;
        let db_timeout_ms = match lookup("SIMIAN_DB_TIMEOUT_MS") {
            Some(v) => v
                .parse::<u64>()
                .ok()
                .filter(|ms| *ms > 0)
                .ok_or(ConfigError::Invalid("SIMIAN_DB_TIMEOUT_MS"))?,
            None => DEFAULT_DB_TIMEOUT_MS,
        };
        let firebase_project_id = lookup("SIMIAN_FIREBASE_PROJECT_ID")
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty());
        let marker_key = match lookup("SIMIAN_MARKER_KEY").filter(|v| !v.is_empty()) {
            Some(v) => Some(
                crate::auth::MarkerKey::from_hex(&v)
                    .ok_or(ConfigError::Invalid("SIMIAN_MARKER_KEY"))?,
            ),
            None => None,
        };
        let geocoding_api_key = lookup("SIMIAN_GEOCODING_API_KEY")
            .and_then(|v| simian_integrations::geocoding::ApiKey::new(&v));
        let firebase_project_number = match lookup("SIMIAN_FIREBASE_PROJECT_NUMBER")
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
        {
            Some(v) if v.bytes().all(|b| b.is_ascii_digit()) => Some(v),
            Some(_) => return Err(ConfigError::Invalid("SIMIAN_FIREBASE_PROJECT_NUMBER")),
            None => None,
        };
        let appcheck_app_ids = lookup("SIMIAN_APPCHECK_APP_IDS")
            .map(|v| {
                v.split(',')
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        Ok(Config {
            database_url,
            bind_addr,
            db_timeout: Duration::from_millis(db_timeout_ms),
            firebase_project_id,
            marker_key,
            geocoding_api_key,
            firebase_project_number,
            appcheck_app_ids,
        })
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &"<redacted>")
            .field("bind_addr", &self.bind_addr)
            .field("db_timeout", &self.db_timeout)
            .field("firebase_project_id", &self.firebase_project_id)
            .field("marker_key", &self.marker_key)
            .field("geocoding_api_key", &self.geocoding_api_key)
            .field("firebase_project_number", &self.firebase_project_number)
            .field("appcheck_app_ids", &self.appcheck_app_ids.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |key| pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    #[test]
    fn config_requires_database_url() {
        assert_eq!(
            Config::from_lookup(lookup(&[])).unwrap_err(),
            ConfigError::Missing("SIMIAN_DATABASE_URL")
        );
    }

    #[test]
    fn config_defaults_and_redacts_url() {
        let c =
            Config::from_lookup(lookup(&[("SIMIAN_DATABASE_URL", "postgres://u@h/db")])).unwrap();
        assert_eq!(c.bind_addr, DEFAULT_BIND_ADDR.parse().unwrap());
        assert_eq!(c.db_timeout, Duration::from_millis(DEFAULT_DB_TIMEOUT_MS));
        assert!(!format!("{c:?}").contains("postgres://"));
    }

    #[test]
    fn story_4_2_auth_config_is_optional_validated_and_redacted() {
        let base = ("SIMIAN_DATABASE_URL", "postgres://u@h/db");
        let c = Config::from_lookup(lookup(&[base])).unwrap();
        assert!(c.firebase_project_id.is_none() && c.marker_key.is_none());
        let key = "ab".repeat(32);
        let c = Config::from_lookup(lookup(&[
            base,
            ("SIMIAN_FIREBASE_PROJECT_ID", "demo"),
            ("SIMIAN_MARKER_KEY", &key),
        ]))
        .unwrap();
        assert_eq!(c.firebase_project_id.as_deref(), Some("demo"));
        assert!(!format!("{c:?}").contains(&key));
        let r = Config::from_lookup(lookup(&[base, ("SIMIAN_MARKER_KEY", "abcd")]));
        assert_eq!(r.unwrap_err(), ConfigError::Invalid("SIMIAN_MARKER_KEY"));
    }

    #[test]
    fn story_5_3_geocoding_key_is_optional_trimmed_and_redacted() {
        let base = ("SIMIAN_DATABASE_URL", "postgres://u@h/db");
        assert!(
            Config::from_lookup(lookup(&[base]))
                .unwrap()
                .geocoding_api_key
                .is_none()
        );
        let blank = Config::from_lookup(lookup(&[base, ("SIMIAN_GEOCODING_API_KEY", "  ")]));
        assert!(blank.unwrap().geocoding_api_key.is_none());
        let c = Config::from_lookup(lookup(&[base, ("SIMIAN_GEOCODING_API_KEY", " geo-key-1 ")]))
            .unwrap();
        assert_eq!(
            c.geocoding_api_key,
            simian_integrations::geocoding::ApiKey::new("geo-key-1")
        );
        assert!(!format!("{c:?}").contains("geo-key-1"));
    }

    #[test]
    fn story_4_3_appcheck_config_is_optional_parsed_and_validated() {
        let base = ("SIMIAN_DATABASE_URL", "postgres://u@h/db");
        let c = Config::from_lookup(lookup(&[base])).unwrap();
        assert!(c.firebase_project_number.is_none() && c.appcheck_app_ids.is_empty());
        let c = Config::from_lookup(lookup(&[
            base,
            ("SIMIAN_FIREBASE_PROJECT_NUMBER", " 123456789012 "),
            ("SIMIAN_APPCHECK_APP_IDS", " 1:1:ios:a , ,1:1:android:b,"),
        ]))
        .unwrap();
        assert_eq!(c.firebase_project_number.as_deref(), Some("123456789012"));
        assert_eq!(c.appcheck_app_ids, ["1:1:ios:a", "1:1:android:b"]);
        assert!(!format!("{c:?}").contains("1:1:ios:a"));
        let c = Config::from_lookup(lookup(&[
            base,
            ("SIMIAN_FIREBASE_PROJECT_NUMBER", "  "),
            ("SIMIAN_APPCHECK_APP_IDS", " , "),
        ]))
        .unwrap();
        assert!(c.firebase_project_number.is_none() && c.appcheck_app_ids.is_empty());
        for bad in ["demo-project", "12a", "-1", "１２"] {
            let r = Config::from_lookup(lookup(&[base, ("SIMIAN_FIREBASE_PROJECT_NUMBER", bad)]));
            assert_eq!(
                r.unwrap_err(),
                ConfigError::Invalid("SIMIAN_FIREBASE_PROJECT_NUMBER"),
                "{bad}"
            );
        }
    }

    #[test]
    fn config_rejects_bad_timeout() {
        let r = Config::from_lookup(lookup(&[
            ("SIMIAN_DATABASE_URL", "postgres://u@h/db"),
            ("SIMIAN_DB_TIMEOUT_MS", "0"),
        ]));
        assert_eq!(r.unwrap_err(), ConfigError::Invalid("SIMIAN_DB_TIMEOUT_MS"));
    }
}
