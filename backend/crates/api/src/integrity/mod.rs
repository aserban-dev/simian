//! App Check on secured routes (AD-13, ADR 0038, FR-54.AC-2, story 4-3): a route layer
//! that, while integrity is enforced, refuses a request whose `X-Firebase-AppCheck`
//! token does not verify with 401 `integrity_required`, before the handler (and
//! `AuthUser`) runs. When the App Check keys cannot be fetched (`appcheck_jwks` off,
//! refused or failing) it answers 503 `unavailable` instead (ADR 0040). Enforced follows the `integrity.enabled` switch exactly as
//! `GET /config` serves it. Logs carry only `event = integrity_rejected` and a stable
//! `error_code`, never the token, app id or header.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;
use std::collections::{BTreeMap, BTreeSet};

use simian_domain::flags::{self, Flags};
use simian_integrations::appcheck::{AppCheckError, AppCheckVerifier};
use tracing::warn;

use crate::config::client::{APPROVED, ROWS_BY_KEY};
use crate::{AppState, problem};

/// The client key that turns App Check on (AD-15).
pub const SWITCH_KEY: &str = "integrity.enabled";
/// The App Check token header.
pub const HEADER: &str = "x-firebase-appcheck";
/// `error_code` when enforced but `SIMIAN_FIREBASE_PROJECT_NUMBER` or
/// `SIMIAN_APPCHECK_APP_IDS` is unset (fail closed).
pub const NOT_CONFIGURED: &str = "appcheck_not_configured";

/// Everything the layer needs. The default is unconfigured, with `rows_approved` from
/// the embedded register: enforced requests are then refused with
/// `error_code = appcheck_not_configured`.
#[derive(Clone)]
pub struct Integrity {
    pub verifier: Option<Arc<AppCheckVerifier>>,
    /// Whether every register row mapped to `integrity.enabled` is `Approved`; tests
    /// override it.
    pub rows_approved: bool,
    /// Unix seconds; injectable so tests need no wall clock (T-5).
    pub clock: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl Default for Integrity {
    fn default() -> Self {
        Integrity::from_register(&ROWS_BY_KEY, &APPROVED)
    }
}

impl Integrity {
    /// Unconfigured, with `rows_approved` computed from `rows_by_key` and `approved` the
    /// same way `GET /config` computes the `integrity.enabled` approval.
    pub fn from_register(
        rows_by_key: &BTreeMap<String, Vec<String>>,
        approved: &BTreeSet<String>,
    ) -> Self {
        Integrity {
            verifier: None,
            rows_approved: flags::rows_approved(SWITCH_KEY, rows_by_key, approved),
            clock: Arc::new(crate::auth::system_clock),
        }
    }

    /// The effective `integrity.enabled`: the flag and the register approval, as
    /// `GET /config` serves it to the app.
    pub fn enforced(&self, flags: &Flags) -> bool {
        self.rows_approved && flags.switch(SWITCH_KEY)
    }
}

fn reject(code: &'static str) -> Response {
    warn!(event = "integrity_rejected", error_code = code);
    problem(
        StatusCode::UNAUTHORIZED,
        "integrity_required",
        "Unauthorized",
    )
}

/// Route layer for every `secured` route in `ROUTES`.
pub async fn require(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let integrity = &state.integrity;
    if !integrity.enforced(&state.flags.snapshot()) {
        return next.run(request).await;
    }
    let Some(verifier) = &integrity.verifier else {
        return reject(NOT_CONFIGURED);
    };
    let token = request
        .headers()
        .get(HEADER)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|t| !t.is_empty());
    let Some(token) = token else {
        return reject(AppCheckError::Missing.code());
    };
    match verifier.verify(token, (integrity.clock)()).await {
        Ok(()) => next.run(request).await,
        Err(e @ AppCheckError::KeysUnavailable) => {
            warn!(event = "integrity_unavailable", error_code = e.code());
            problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "Service Unavailable",
            )
        }
        Err(e) => reject(e.code()),
    }
}
