//! Seed configuration, read only from `SIMIAN_*` environment variables (C-4).

use std::fmt;
use std::time::Duration;

const DEFAULT_DB_TIMEOUT_MS: u64 = 2000;

#[derive(Clone)]
pub struct Config {
    /// `SIMIAN_DATABASE_URL` (required). Never logged or printed.
    pub database_url: String,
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
            db_timeout: Duration::from_millis(db_timeout_ms),
        })
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("database_url", &"<redacted>")
            .field("db_timeout", &self.db_timeout)
            .finish()
    }
}
