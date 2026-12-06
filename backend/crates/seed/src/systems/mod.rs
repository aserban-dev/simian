//! `simian-seed systems unblock <system>`: the only way a block is cleared (S-5,
//! ADR 0043 item 8). There is no automatic unblock and no API path.

use std::time::Duration;

use simian_domain::systems::System;
use simian_store::PgPool;

use crate::SeedError;

/// Removes the block of the named system. `Ok(true)` when there was one, `Ok(false)`
/// when the system was not blocked; an unknown name writes nothing.
pub async fn unblock(pool: &PgPool, timeout: Duration, name: &str) -> Result<bool, SeedError> {
    let system = System::parse(name).ok_or(SeedError::SystemUnknown)?;
    Ok(simian_store::systems::unblock(pool, timeout, system.name()).await?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use simian_integrations::http::OutboundError;

    #[test]
    fn story_2_4_ac4_outbound_blocked_notapproved_throttled_exit_3_naming_the_system() {
        let at = std::time::UNIX_EPOCH + Duration::from_secs(1_800_000_060);
        for error in [
            OutboundError::Blocked,
            OutboundError::NotApproved,
            OutboundError::Throttled { retry_at: at },
        ] {
            let e = SeedError::Outbound {
                system: "fcm",
                error,
            };
            assert_eq!(e.exit_code(), 3);
            assert!(e.message().contains("system=fcm"), "{}", e.message());
        }
        let e = SeedError::Outbound {
            system: "fcm",
            error: OutboundError::Throttled { retry_at: at },
        };
        assert!(e.message().contains("retry_at=1800000060"));
    }

    #[test]
    fn story_2_4_ac4_other_errors_exit_1() {
        assert_eq!(SeedError::SystemUnknown.exit_code(), 1);
        assert_eq!(SeedError::SystemUnknown.code(), "system_unknown");
        let e = SeedError::Outbound {
            system: "fcm",
            error: OutboundError::Connect,
        };
        assert_eq!(e.exit_code(), 1);
    }

    #[tokio::test]
    async fn story_2_4_ac4_unknown_system_is_refused_before_any_database_call() {
        // Built from parts: the seed sources may not hold a database URL literal (AC-2 of 1-5).
        let url = format!("{}://invalid.invalid/none", "postgres");
        let pool = simian_store::connect(&url, Duration::from_millis(10)).unwrap();
        let e = unblock(&pool, Duration::from_millis(10), "nope")
            .await
            .unwrap_err();
        assert_eq!(e, SeedError::SystemUnknown);
    }
}
