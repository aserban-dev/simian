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
        Ok(Config {
            database_url,
            bind_addr,
            db_timeout: Duration::from_millis(db_timeout_ms),
        })
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &"<redacted>")
            .field("bind_addr", &self.bind_addr)
            .field("db_timeout", &self.db_timeout)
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
    fn config_rejects_bad_timeout() {
        let r = Config::from_lookup(lookup(&[
            ("SIMIAN_DATABASE_URL", "postgres://u@h/db"),
            ("SIMIAN_DB_TIMEOUT_MS", "0"),
        ]));
        assert_eq!(r.unwrap_err(), ConfigError::Invalid("SIMIAN_DB_TIMEOUT_MS"));
    }
}
