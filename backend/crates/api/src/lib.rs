//! HTTP API: router, probes, request logging and startup.

pub mod addresses;
pub mod auth;
pub mod catalogue;
pub mod config;
pub mod credits;
pub mod currencies;
pub mod integrity;
pub mod jobs;
pub mod ratelimit;
pub mod telemetry;

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::{MatchedPath, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, delete, get, patch, post};
use simian_store::PgPool;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::config::Config;

// Declared per AD-1 so the dependency direction is fixed before code uses it.
use simian_integrations as _;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    /// Timeout of each DB call (C-8).
    pub db_timeout: Duration,
    /// The `flags` table, reloaded every 60 s (AD-15).
    pub flags: config::flags::FlagsCache,
    /// Token verification and the user store behind `AuthUser` (AD-5, story 4-2).
    pub auth: auth::Auth,
    /// Geocodes an address once per save (story 5-3); `None` when
    /// `SIMIAN_GEOCODING_API_KEY` is unset, so saves answer 503.
    pub geocoder: Option<Arc<dyn simian_domain::address::Geocoder>>,
    /// App Check on `secured` routes (AD-13, story 4-3).
    pub integrity: integrity::Integrity,
}

/// One served route: method, path template, whether the contract secures it with
/// `bearerAuth` + `appCheck` (then the App Check layer runs first) and the handler
/// `app()` registers for it.
pub struct Route {
    pub method: &'static str,
    pub path: &'static str,
    pub secured: bool,
    handler: fn() -> MethodRouter<AppState>,
}

/// Every served route; `app()` registers exactly these, and the `contract_routes`
/// test compares them with `openapi/simian.yaml` (AD-3).
pub const ROUTES: &[Route] = &[
    Route {
        method: "GET",
        path: "/healthz",
        secured: false,
        handler: || get(healthz),
    },
    Route {
        method: "GET",
        path: "/readyz",
        secured: false,
        handler: || get(readyz),
    },
    Route {
        method: "GET",
        path: "/config",
        secured: false,
        handler: || get(config::client::get_config),
    },
    Route {
        method: "GET",
        path: "/categories",
        secured: false,
        handler: || get(catalogue::list_categories),
    },
    Route {
        method: "GET",
        path: "/products",
        secured: false,
        handler: || get(catalogue::list_products),
    },
    Route {
        method: "GET",
        path: "/products/{id}",
        secured: false,
        handler: || get(catalogue::get_product),
    },
    Route {
        method: "GET",
        path: "/credits",
        secured: false,
        handler: || get(credits::list_credits),
    },
    Route {
        method: "GET",
        path: "/currencies",
        secured: false,
        handler: || get(currencies::list_currencies),
    },
    Route {
        method: "GET",
        path: "/me",
        secured: true,
        handler: || get(auth::me::get_me),
    },
    Route {
        method: "PATCH",
        path: "/me",
        secured: true,
        handler: || patch(auth::me::patch_me),
    },
    Route {
        method: "GET",
        path: "/me/addresses",
        secured: true,
        handler: || get(addresses::list_addresses),
    },
    Route {
        method: "POST",
        path: "/me/addresses",
        secured: true,
        handler: || post(addresses::create_address),
    },
    Route {
        method: "PATCH",
        path: "/me/addresses/{id}",
        secured: true,
        handler: || patch(addresses::update_address),
    },
    Route {
        method: "DELETE",
        path: "/me/addresses/{id}",
        secured: true,
        handler: || delete(addresses::delete_address),
    },
];

/// Builds the router with the probes, the App Check layer on `secured` routes and the
/// request-log middleware.
pub fn app(state: AppState) -> Router {
    ROUTES
        .iter()
        .fold(Router::new(), |router, route| {
            let handler = (route.handler)();
            let handler = if route.secured {
                handler.route_layer(middleware::from_fn_with_state(
                    state.clone(),
                    integrity::require,
                ))
            } else {
                handler
            };
            router.route(route.path, handler)
        })
        .route_layer(middleware::from_fn(log_request))
        .with_state(state)
}

/// Why startup stopped; `code` goes to the `error_code` log field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum StartupError {
    #[error("could not connect to the database")]
    Connect(#[source] simian_store::StoreError),
    #[error("could not apply migrations")]
    Migration(#[source] simian_store::StoreError),
    #[error("could not load flags")]
    Flags(#[source] simian_store::StoreError),
}

impl StartupError {
    pub fn code(self) -> &'static str {
        match self {
            StartupError::Connect(_) => "db_connect_failed",
            StartupError::Migration(_) => "migration_failed",
            StartupError::Flags(_) => "flags_load_failed",
        }
    }
}

/// Upper bound for applying all pending migrations, lock wait included (C-8).
pub const MIGRATION_TIMEOUT: Duration = Duration::from_secs(300);

/// Connects to the database and applies pending migrations under the advisory lock.
pub async fn prepare(config: &Config) -> Result<AppState, StartupError> {
    prepare_with_sources(config, None, None).await
}

/// [`prepare`] with the key source of the Firebase verifier; `None` uses Google's
/// through the outbound client. Auth stays unconfigured (fail closed) unless both
/// `SIMIAN_FIREBASE_PROJECT_ID` and `SIMIAN_MARKER_KEY` are set.
pub async fn prepare_with(
    config: &Config,
    key_source: Option<Arc<dyn simian_integrations::firebase::KeySource>>,
) -> Result<AppState, StartupError> {
    prepare_with_sources(config, key_source, None).await
}

/// [`prepare_with`] plus the key source of the App Check verifier; `None` uses the App
/// Check JWKS through the outbound client. App Check stays unconfigured (enforced
/// requests fail closed) unless both `SIMIAN_FIREBASE_PROJECT_NUMBER` and
/// `SIMIAN_APPCHECK_APP_IDS` are set.
pub async fn prepare_with_sources(
    config: &Config,
    key_source: Option<Arc<dyn simian_integrations::firebase::KeySource>>,
    appcheck_source: Option<Arc<dyn simian_integrations::firebase::KeySource>>,
) -> Result<AppState, StartupError> {
    let fail = |e: StartupError| {
        error!(event = "startup_failed", error_code = e.code());
        e
    };
    let pool = simian_store::connect(&config.database_url, config.db_timeout)
        .map_err(|e| fail(StartupError::Connect(e)))?;
    simian_store::ping(&pool, config.db_timeout)
        .await
        .map_err(|e| fail(StartupError::Connect(e)))?;
    simian_store::migrate(&pool, MIGRATION_TIMEOUT)
        .await
        .map_err(|e| fail(StartupError::Migration(e)))?;
    info!(event = "migrations_applied");
    let flags = config::flags::FlagsCache::default();
    config::flags::reload_once(&pool, config.db_timeout, &flags)
        .await
        .map_err(|e| fail(StartupError::Flags(e)))?;
    let outbound = outbound_client(config, &pool, &flags);
    let auth = build_auth(config, &pool, outbound.clone(), key_source);
    let integrity = build_integrity(config, outbound.clone(), appcheck_source);
    let geocoder = build_geocoder(config, outbound);
    Ok(AppState {
        pool,
        db_timeout: config.db_timeout,
        flags,
        auth,
        geocoder,
        integrity,
    })
}

type Outbound = Result<
    Arc<simian_integrations::http::OutboundClient>,
    simian_integrations::http::OutboundError,
>;

/// The one production `OutboundClient` of the API, over `PgSystemState` and the live
/// `FlagsCache` switches (story 2-4).
fn outbound_client(config: &Config, pool: &PgPool, flags: &config::flags::FlagsCache) -> Outbound {
    use simian_domain::systems::SystemState;
    let state: Arc<dyn SystemState> = Arc::new(simian_store::systems::PgSystemState::new(
        pool.clone(),
        config.db_timeout,
    ));
    simian_integrations::http::OutboundClient::new(Arc::new(flags.clone()), state).map(Arc::new)
}

/// The Google geocoder when `SIMIAN_GEOCODING_API_KEY` is set (story 5-3), else `None`.
fn build_geocoder(
    config: &Config,
    outbound: Outbound,
) -> Option<Arc<dyn simian_domain::address::Geocoder>> {
    let Some(key) = &config.geocoding_api_key else {
        warn!(
            event = "geocoding_not_configured",
            error_code = "geocoding_not_configured"
        );
        return None;
    };
    match outbound {
        Ok(client) => Some(Arc::new(
            simian_integrations::geocoding::GoogleGeocoder::new(client, key.clone()),
        )),
        Err(e) => {
            warn!(event = "geocoding_not_configured", error_code = e.code());
            None
        }
    }
}

/// The App Check verifier when both App Check variables are set (story 4-3), else
/// unconfigured, so enforced requests fail closed.
fn build_integrity(
    config: &Config,
    outbound: Outbound,
    key_source: Option<Arc<dyn simian_integrations::firebase::KeySource>>,
) -> integrity::Integrity {
    let mut built = integrity::Integrity::default();
    let unconfigured = |code: &'static str| {
        warn!(event = "appcheck_not_configured", error_code = code);
    };
    let Some(number) = &config.firebase_project_number else {
        unconfigured("config_missing");
        return built;
    };
    if config.appcheck_app_ids.is_empty() {
        unconfigured("config_missing");
        return built;
    }
    let source = match key_source {
        Some(s) => s,
        None => match outbound {
            Ok(client) => Arc::new(simian_integrations::appcheck::AppCheckKeySource::new(
                client,
            )),
            Err(e) => {
                unconfigured(e.code());
                return built;
            }
        },
    };
    built.verifier = Some(Arc::new(
        simian_integrations::appcheck::AppCheckVerifier::new(
            number,
            config.appcheck_app_ids.clone(),
            source,
        ),
    ));
    built
}

fn build_auth(
    config: &Config,
    pool: &PgPool,
    outbound: Outbound,
    key_source: Option<Arc<dyn simian_integrations::firebase::KeySource>>,
) -> auth::Auth {
    let mut built = auth::Auth {
        accounts: Some(Arc::new(simian_store::users::PgAccountStore::new(
            pool.clone(),
            config.db_timeout,
        ))),
        ..Default::default()
    };
    let (Some(project), Some(key)) = (&config.firebase_project_id, &config.marker_key) else {
        warn!(
            event = "auth_not_configured",
            error_code = "auth_not_configured"
        );
        return built;
    };
    let source = match key_source {
        Some(s) => s,
        None => match outbound {
            Ok(client) => Arc::new(simian_integrations::firebase::GoogleKeySource::new(client)),
            Err(e) => {
                warn!(event = "auth_not_configured", error_code = e.code());
                return built;
            }
        },
    };
    built.verifier = Some(Arc::new(
        simian_integrations::firebase::FirebaseVerifier::new(project.clone(), source),
    ));
    built.marker_key = Some(Arc::new(key.clone()));
    built
}

async fn healthz() -> StatusCode {
    StatusCode::OK
}

async fn readyz(State(state): State<AppState>) -> Response {
    match simian_store::ping(&state.pool, state.db_timeout).await {
        Ok(()) => StatusCode::OK.into_response(),
        Err(e) => {
            warn!(event = "readiness_failed", error_code = e.code());
            problem(
                StatusCode::SERVICE_UNAVAILABLE,
                "unavailable",
                "Service Unavailable",
            )
        }
    }
}

/// An `application/problem+json` error body `{type, title, status, code}`.
pub(crate) fn problem(status: StatusCode, code: &str, title: &str) -> Response {
    let body = serde_json::json!({
        "type": "about:blank",
        "title": title,
        "status": status.as_u16(),
        "code": code,
    });
    (
        status,
        [(header::CONTENT_TYPE, "application/problem+json")],
        body.to_string(),
    )
        .into_response()
}

/// A 400 `validation_failed` problem naming the rejected parameter and why (ADR 0037).
pub(crate) fn validation_failed(field: &str, reason: &str) -> Response {
    validation_failed_fields(serde_json::json!({ field: reason }))
}

/// A 400 `validation_failed` problem with a `fields` object of field → reason.
pub(crate) fn validation_failed_fields(fields: serde_json::Value) -> Response {
    let body = serde_json::json!({
        "type": "about:blank",
        "title": "Bad Request",
        "status": 400,
        "code": "validation_failed",
        "fields": fields,
    });
    (
        StatusCode::BAD_REQUEST,
        [(header::CONTENT_TYPE, "application/problem+json")],
        body.to_string(),
    )
        .into_response()
}

/// Logs one `http_request` line per routed request; `route` is the `MatchedPath` template.
async fn log_request(request: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = request.method().clone();
    let route = request
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_owned());
    let response = next.run(request).await;
    info!(
        target: "simian_api::http",
        event = "http_request",
        request_id = %Uuid::now_v7(),
        route = route.as_deref().unwrap_or("unmatched"),
        method = method.as_str(),
        status = response.status().as_u16(),
        duration_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX),
    );
    response
}
