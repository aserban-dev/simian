//! The backend's external systems (AD-16). Each variant names one row of
//! `docs/source-register.md` (its `System` column) and has one kill switch,
//! `systems.<name>.enabled` (AD-15). The dev-only sources exist only under the
//! `dev-sources` cargo feature, which public builds never enable (ADR 0043 item 12).

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

/// Throttle events within this window are counted toward a block (ADR 0043 item 8).
pub const THROTTLE_WINDOW: Duration = Duration::from_secs(10 * 60);
/// The throttle event that reaches this count in the window blocks the system.
pub const THROTTLE_LIMIT: u32 = 3;

/// Whether `count` throttle events inside [`THROTTLE_WINDOW`] block the system.
pub fn should_block(count: u32) -> bool {
    count >= THROTTLE_LIMIT
}

/// Why a system is blocked; `code()` is the stored `reason_code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockReason {
    ThrottleRepeated,
    Http403,
    Http451,
    CredentialRejected,
}

impl BlockReason {
    pub fn code(self) -> &'static str {
        match self {
            BlockReason::ThrottleRepeated => "throttle_repeated",
            BlockReason::Http403 => "http_403",
            BlockReason::Http451 => "http_451",
            BlockReason::CredentialRejected => "credential_rejected",
        }
    }

    pub fn parse(code: &str) -> Option<BlockReason> {
        [
            BlockReason::ThrottleRepeated,
            BlockReason::Http403,
            BlockReason::Http451,
            BlockReason::CredentialRejected,
        ]
        .into_iter()
        .find(|r| r.code() == code)
    }
}

/// What the state store says about one system right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SystemStatus {
    pub blocked: Option<BlockReason>,
    /// Time left on the hold; `None` when there is none or it has passed.
    pub hold_remaining: Option<Duration>,
}

/// The state store could not be read or written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("system state unavailable")]
pub struct StateError;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Holds, throttle events and blocks, shared by every process (AD-19). Implemented by
/// `simian_store::systems`; the outbound client reads it uncached on every call.
pub trait SystemState: Send + Sync {
    fn status(&self, system: System) -> BoxFuture<'_, Result<SystemStatus, StateError>>;

    /// Sets the hold to `max(existing, now + wait)` and returns the time it has left.
    /// `long` marks a request for more than the in-line wait.
    fn hold(
        &self,
        system: System,
        wait: Duration,
        long: bool,
    ) -> BoxFuture<'_, Result<Duration, StateError>>;

    /// Records a throttle event; returns how many fall inside [`THROTTLE_WINDOW`],
    /// this one included.
    fn record_throttle_event(&self, system: System) -> BoxFuture<'_, Result<u32, StateError>>;

    /// Blocks the system; an existing block keeps its first reason.
    fn block(&self, system: System, reason: BlockReason) -> BoxFuture<'_, Result<(), StateError>>;
}

/// An external system the backend may call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum System {
    FirebaseJwks,
    AppcheckJwks,
    GoogleOauthToken,
    IdentityToolkit,
    Fcm,
    Geocoding,
    R2Upload,
    CdnPublic,
    Pixabay,
    Openverse,
    Burst,
    #[cfg(feature = "dev-sources")]
    Dummyjson,
    #[cfg(feature = "dev-sources")]
    Fakestoreapi,
    #[cfg(feature = "dev-sources")]
    LoremPicsum,
}

impl System {
    /// Every variant, in declaration order.
    pub const ALL: &'static [System] = &[
        System::FirebaseJwks,
        System::AppcheckJwks,
        System::GoogleOauthToken,
        System::IdentityToolkit,
        System::Fcm,
        System::Geocoding,
        System::R2Upload,
        System::CdnPublic,
        System::Pixabay,
        System::Openverse,
        System::Burst,
        #[cfg(feature = "dev-sources")]
        System::Dummyjson,
        #[cfg(feature = "dev-sources")]
        System::Fakestoreapi,
        #[cfg(feature = "dev-sources")]
        System::LoremPicsum,
    ];

    /// The `snake_case` name used in flag keys, logs and the register.
    pub fn name(self) -> &'static str {
        match self {
            System::FirebaseJwks => "firebase_jwks",
            System::AppcheckJwks => "appcheck_jwks",
            System::GoogleOauthToken => "google_oauth_token",
            System::IdentityToolkit => "identity_toolkit",
            System::Fcm => "fcm",
            System::Geocoding => "geocoding",
            System::R2Upload => "r2_upload",
            System::CdnPublic => "cdn_public",
            System::Pixabay => "pixabay",
            System::Openverse => "openverse",
            System::Burst => "burst",
            #[cfg(feature = "dev-sources")]
            System::Dummyjson => "dummyjson",
            #[cfg(feature = "dev-sources")]
            System::Fakestoreapi => "fakestoreapi",
            #[cfg(feature = "dev-sources")]
            System::LoremPicsum => "lorem_picsum",
        }
    }

    /// The variant with this `name()`.
    pub fn parse(name: &str) -> Option<System> {
        System::ALL.iter().copied().find(|s| s.name() == name)
    }

    /// The variant's kill-switch key.
    pub fn switch_key(self) -> String {
        format!("systems.{}.enabled", self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lists_every_variant_once_with_distinct_names() {
        // A match with no wildcard: a new variant fails to compile here until it is in ALL.
        let mut seen = std::collections::BTreeSet::new();
        for &s in System::ALL {
            match s {
                System::FirebaseJwks
                | System::AppcheckJwks
                | System::GoogleOauthToken
                | System::IdentityToolkit
                | System::Fcm
                | System::Geocoding
                | System::R2Upload
                | System::CdnPublic
                | System::Pixabay
                | System::Openverse
                | System::Burst => {}
                #[cfg(feature = "dev-sources")]
                System::Dummyjson | System::Fakestoreapi | System::LoremPicsum => {}
            }
            seen.insert(s);
        }
        assert_eq!(seen.len(), System::ALL.len());
        let names: std::collections::BTreeSet<_> = System::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(names.len(), System::ALL.len());
    }

    #[test]
    fn story_2_4_ac2_parse_round_trips_names_and_rejects_unknown() {
        for &s in System::ALL {
            assert_eq!(System::parse(s.name()), Some(s));
        }
        assert_eq!(System::parse("nope"), None);
        assert_eq!(System::parse(""), None);
    }

    #[test]
    fn story_2_4_ac2_third_throttle_event_blocks() {
        assert!(!should_block(THROTTLE_LIMIT - 1));
        assert!(should_block(THROTTLE_LIMIT));
        assert!(should_block(THROTTLE_LIMIT + 1));
    }

    #[test]
    fn story_2_4_ac2_block_reason_codes_round_trip() {
        for r in [
            BlockReason::ThrottleRepeated,
            BlockReason::Http403,
            BlockReason::Http451,
            BlockReason::CredentialRejected,
        ] {
            assert_eq!(BlockReason::parse(r.code()), Some(r));
        }
        assert_eq!(BlockReason::parse("other"), None);
    }

    #[cfg(feature = "dev-sources")]
    #[test]
    fn story_2_3_ac2_dev_sources_exist_with_switch_keys_under_the_feature() {
        for s in [System::Dummyjson, System::Fakestoreapi, System::LoremPicsum] {
            assert!(System::ALL.contains(&s));
            assert_eq!(s.switch_key(), format!("systems.{}.enabled", s.name()));
        }
    }

    #[cfg(not(feature = "dev-sources"))]
    #[test]
    fn story_2_3_ac2_without_the_feature_only_the_public_systems_exist() {
        assert_eq!(System::ALL.len(), 11);
        assert!(
            System::ALL
                .iter()
                .all(|s| !matches!(s.name(), "dummyjson" | "fakestoreapi" | "lorem_picsum"))
        );
    }
}
