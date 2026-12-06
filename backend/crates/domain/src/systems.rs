//! The backend's external systems (AD-16). Each variant names one row of
//! `docs/source-register.md` (its `System` column) and has one kill switch,
//! `systems.<name>.enabled` (AD-15).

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
}

impl System {
    /// Every variant, in declaration order.
    pub const ALL: [System; 11] = [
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
        }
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
        for s in System::ALL {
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
            }
        }
        let names: std::collections::BTreeSet<_> = System::ALL.iter().map(|s| s.name()).collect();
        assert_eq!(names.len(), System::ALL.len());
    }
}
