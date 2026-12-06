//! The backend's external systems (AD-16). Each variant names one row of
//! `docs/source-register.md` (its `System` column) and has one kill switch,
//! `systems.<name>.enabled` (AD-15). The dev-only sources exist only under the
//! `dev-sources` cargo feature, which public builds never enable (ADR 0043 item 12).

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
