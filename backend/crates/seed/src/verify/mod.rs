//! `simian-seed verify` (story 11-4, SM-3, FR-61.AC-4): checks that every product has an
//! image and that the CDN answers 200 to a `HEAD` for each stored thumbnail and detail path.
//!
//! Every request goes through [`HttpPort`] (production: `OutboundClient`) as
//! [`System::CdnPublic`], so the call is refused before any I/O unless the `cdn_public`
//! register row is `Approved` and its `Domain` is the configured host. Verify applies no
//! migration and writes no catalogue row; the outbound client may still record a hold,
//! throttle event or block for `cdn_public` (S-5, story 2-4). Output is product ids, stored
//! relative paths, counts and codes only, never a full URL, a header or a body (C-9).

use std::fmt;
use std::time::Duration;

use simian_domain::systems::System;
use simian_integrations::http::{Method, OutboundClient, OutboundError, OutboundRequest};
use simian_store::catalogue::ProductImagePaths;
use uuid::Uuid;

use crate::config::ConfigError;
use crate::images::HttpPort;

/// The variable naming the CDN base URL (same name as the mobile config).
pub const CDN_BASE_URL_VAR: &str = "SIMIAN_CDN_BASE_URL";

/// Verify settings, read only from `SIMIAN_*` variables (C-4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyConfig {
    /// The CDN origin, `https://<host>`, without a trailing `/`.
    pub cdn_base: String,
}

impl VerifyConfig {
    /// Reads `SIMIAN_CDN_BASE_URL`: `https`, a host, no userinfo, port, path, query or
    /// fragment; a trailing `/` is optional.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let raw = lookup(CDN_BASE_URL_VAR)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .ok_or(ConfigError::Missing(CDN_BASE_URL_VAR))?;
        let invalid = ConfigError::Invalid(CDN_BASE_URL_VAR);
        let rest = raw.strip_prefix("https://").ok_or(invalid.clone())?;
        let authority = rest.strip_suffix('/').unwrap_or(rest);
        // `url` drops a default port, so reject any `:` (port) or `@` (userinfo) by hand.
        if authority.is_empty()
            || authority
                .chars()
                .any(|c| matches!(c, ':' | '@' | '/' | '?' | '#' | '\\') || c.is_whitespace())
        {
            return Err(invalid);
        }
        let parsed = url::Url::parse(&raw).map_err(|_| invalid.clone())?;
        if parsed.scheme() != "https"
            || parsed.host_str().is_none_or(str::is_empty)
            || !parsed.username().is_empty()
            || parsed.password().is_some()
            || parsed.port().is_some()
            || parsed.path() != "/"
            || parsed.query().is_some()
            || parsed.fragment().is_some()
        {
            return Err(invalid);
        }
        Ok(VerifyConfig {
            cdn_base: format!("https://{authority}"),
        })
    }
}

/// Why a verify run stopped; [`VerifyError::code`] is the only thing printed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VerifyError {
    /// The catalogue has no product, so there is nothing to verify.
    #[error("no products to verify")]
    NoProducts,
}

impl VerifyError {
    pub fn code(&self) -> &'static str {
        match self {
            VerifyError::NoProducts => "seed_verify_no_products",
        }
    }
}

/// Why one product failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// The product has no `product_images` row.
    NoImage,
    /// The CDN answered this status (not 200) for `path`.
    Status { status: u16, path: String },
    /// The request for `path` failed with this outbound code.
    Request { code: &'static str, path: String },
}

/// One product that fails the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offender {
    pub product_id: Uuid,
    pub reason: Reason,
}

impl fmt::Display for Offender {
    /// `offender <product_id> no_image`, `offender <product_id> http_<status> <path>` or
    /// `offender <product_id> <outbound code> <path>`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.reason {
            Reason::NoImage => write!(f, "offender {} no_image", self.product_id),
            Reason::Status { status, path } => {
                write!(f, "offender {} http_{status} {path}", self.product_id)
            }
            Reason::Request { code, path } => {
                write!(f, "offender {} {code} {path}", self.product_id)
            }
        }
    }
}

/// What a run checked: counts, every offender in product then path order, and the
/// refusal that stopped the run early, if any.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub products: usize,
    pub paths: usize,
    pub offenders: Vec<Offender>,
    /// The outbound client refused `cdn_public` itself; no further path was checked.
    pub stopped: Option<OutboundError>,
}

/// What the command prints and its exit code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// Offender lines, then the summary line.
    pub stdout: Vec<String>,
    /// The failure line, if the run failed.
    pub stderr: Option<String>,
    pub exit_code: u8,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.offenders.is_empty() && self.stopped.is_none()
    }

    /// Offenders found before a refusal are still listed. A refusal exits as
    /// [`crate::SeedError::exit_code`] (3 for not approved, blocked or throttled), other
    /// offenders exit 1 with `seed_verify_failed`, a clean run exits 0.
    pub fn outcome(&self) -> Outcome {
        let mut stdout: Vec<String> = self.offenders.iter().map(Offender::to_string).collect();
        stdout.push(format!(
            "simian-seed: verify products={} paths={} offenders={}",
            self.products,
            self.paths,
            self.offenders.len()
        ));
        let (stderr, exit_code) = match self.stopped {
            Some(error) => {
                let e = crate::SeedError::Outbound {
                    system: System::CdnPublic.name(),
                    error,
                };
                (Some(format!("simian-seed: {}", e.message())), e.exit_code())
            }
            None if !self.offenders.is_empty() => (
                Some(format!(
                    "simian-seed: error seed_verify_failed offenders={}",
                    self.offenders.len()
                )),
                1,
            ),
            None => (None, 0),
        };
        Outcome {
            stdout,
            stderr,
            exit_code,
        }
    }
}

/// True for an error that refuses the system itself (not one path), so the run stops.
fn refuses_system(e: &OutboundError) -> bool {
    match e {
        OutboundError::NotApproved
        | OutboundError::SwitchedOff
        | OutboundError::HostNotAllowed
        | OutboundError::Blocked
        | OutboundError::Throttled { .. }
        | OutboundError::StateUnavailable => true,
        OutboundError::Redirect
        | OutboundError::Connect
        | OutboundError::Timeout
        | OutboundError::Transport => false,
    }
}

/// Sends one `HEAD` per stored path to `<cdn_base>/<path>` as `cdn_public`, in order, and
/// collects the offenders. A product without images is an offender without a request. A
/// refusal of the system itself stops the run and is kept in [`Report::stopped`].
pub async fn run<H: HttpPort>(
    http: &H,
    cdn_base: &str,
    products: &[ProductImagePaths],
) -> Result<Report, VerifyError> {
    if products.is_empty() {
        return Err(VerifyError::NoProducts);
    }
    let base = cdn_base.trim_end_matches('/');
    let mut report = Report {
        products: products.len(),
        ..Report::default()
    };
    for p in products {
        if p.paths.is_empty() {
            report.offenders.push(Offender {
                product_id: p.product_id,
                reason: Reason::NoImage,
            });
            continue;
        }
        for path in &p.paths {
            let url = format!("{base}/{path}");
            let req = OutboundRequest::new(System::CdnPublic, Method::HEAD, url);
            report.paths += 1;
            let reason = match http.send(req).await {
                Ok(resp) if resp.status == 200 => continue,
                Ok(resp) => Reason::Status {
                    status: resp.status,
                    path: path.clone(),
                },
                Err(error) if refuses_system(&error) => {
                    report.stopped = Some(error);
                    return Ok(report);
                }
                Err(error) => Reason::Request {
                    code: error.code(),
                    path: path.clone(),
                },
            };
            report.offenders.push(Offender {
                product_id: p.product_id,
                reason,
            });
        }
    }
    Ok(report)
}

/// The production run: reads the flags and every product's image paths, then checks them
/// with the real client. Applies no migration and writes nothing.
pub async fn run_production(
    pool: &simian_store::PgPool,
    timeout: Duration,
    cfg: VerifyConfig,
) -> Result<Report, crate::SeedError> {
    use std::sync::Arc;
    let rows = simian_store::flags::load_all(pool, timeout).await?;
    let (flags, _) = simian_domain::flags::Flags::from_rows(rows);
    let state = simian_store::systems::PgSystemState::new(pool.clone(), timeout);
    let client = OutboundClient::new(Arc::new(flags), Arc::new(state)).map_err(|error| {
        crate::SeedError::Outbound {
            system: "outbound_client",
            error,
        }
    })?;
    let products = simian_store::catalogue::list_product_image_paths(pool, timeout).await?;
    Ok(run(&client, &cfg.cdn_base, &products).await?)
}
