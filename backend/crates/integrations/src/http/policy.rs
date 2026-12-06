//! Per-variant host pin and timeouts (S-4, C-5, C-8, ADR 0043 items 2 and 4), and the
//! URL check that runs before any I/O.

use std::time::Duration;

use simian_domain::systems::System;
use url::Url;

/// Default connect timeout.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Default request timeout (the whole exchange, body included).
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
/// Request timeout for image downloads and uploads.
pub const IMAGE_TIMEOUT: Duration = Duration::from_secs(60);

/// Where a variant may connect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pin {
    /// Exactly this host (which must lie within the row's `Domain`).
    Host(&'static str),
    /// Exactly the register row's `Domain` (`cdn_public`: no host is known in code).
    RowDomain,
}

/// A variant's fixed rules. Timeouts are required and finite (`Duration`, not `Option`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemPolicy {
    pub pin: Pin,
    /// Also allow any subdomain of the row's `Domain` (image sources and `r2_upload`).
    pub subdomains: bool,
    pub connect_timeout: Duration,
    pub request_timeout: Duration,
}

const fn api(host: &'static str) -> SystemPolicy {
    SystemPolicy {
        pin: Pin::Host(host),
        subdomains: false,
        connect_timeout: CONNECT_TIMEOUT,
        request_timeout: REQUEST_TIMEOUT,
    }
}

const fn images(pin: Pin, subdomains: bool) -> SystemPolicy {
    SystemPolicy {
        pin,
        subdomains,
        connect_timeout: CONNECT_TIMEOUT,
        request_timeout: IMAGE_TIMEOUT,
    }
}

/// The policy of every variant (exhaustive: a new variant fails to compile here).
pub fn policy(system: System) -> SystemPolicy {
    match system {
        System::FirebaseJwks => api("www.googleapis.com"),
        System::AppcheckJwks => api("firebaseappcheck.googleapis.com"),
        System::GoogleOauthToken => api("oauth2.googleapis.com"),
        System::IdentityToolkit => api("identitytoolkit.googleapis.com"),
        System::Fcm => api("fcm.googleapis.com"),
        System::Geocoding => api("maps.googleapis.com"),
        // The account host is `<account>.r2.cloudflarestorage.com`.
        System::R2Upload => images(Pin::Host("r2.cloudflarestorage.com"), true),
        System::CdnPublic => images(Pin::RowDomain, false),
        System::Pixabay => images(Pin::Host("pixabay.com"), true),
        System::Openverse => images(Pin::Host("api.openverse.org"), true),
        System::Burst => images(Pin::Host("burst.shopify.com"), true),
        #[cfg(feature = "dev-sources")]
        System::Dummyjson => api("dummyjson.com"),
        #[cfg(feature = "dev-sources")]
        System::Fakestoreapi => api("fakestoreapi.com"),
        #[cfg(feature = "dev-sources")]
        System::LoremPicsum => images(Pin::Host("picsum.photos"), true),
    }
}

/// Whether the system is a credential exchange, where 401 means our credentials were
/// refused and blocks it (ADR 0043 item 8).
pub fn credential_exchange(system: System) -> bool {
    matches!(system, System::GoogleOauthToken)
}

/// `host` is `domain` or one of its subdomains.
pub fn within(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.') && prefix.len() > 1)
}

/// Accepts only an `https` URL with no userinfo, the default port, and a host that is
/// the pinned host (or, for subdomain variants, any host within the row's `Domain`),
/// always within the row's `Domain`.
pub fn check_url(policy: &SystemPolicy, row_domain: &str, url: &str) -> bool {
    let Ok(url) = Url::parse(url) else {
        return false;
    };
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
    {
        return false;
    }
    let Some(url::Host::Domain(host)) = url.host() else {
        return false;
    };
    let host = host.trim_end_matches('.');
    if !within(host, row_domain) {
        return false;
    }
    let pinned = match policy.pin {
        Pin::Host(h) => h,
        Pin::RowDomain => row_domain,
    };
    host == pinned || policy.subdomains
}
