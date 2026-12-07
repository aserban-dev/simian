//! HTTP API: router, probes, request logging and startup.

pub mod auth;
pub mod catalogue;
pub mod config;
pub mod credits;
pub mod currencies;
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
use axum::routing::{MethodRouter, get, patch};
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
}

/// One served route: method, path template and the handler `app()` registers for it.
pub struct Route {
    pub method: &'static str,
    pub path: &'static str,
    handler: fn() -> MethodRouter<AppState>,
}

/// Every served route; `app()` registers exactly these, and the `contract_routes`
/// test compares them with `openapi/simian.yaml` (AD-3).
pub const ROUTES: &[Route] = &[
    Route {
        method: "GET",
        path: "/healthz",
        handler: || get(healthz),
    },
    Route {
        method: "GET",
        path: "/readyz",
        handler: || get(readyz),
    },
    Route {
        method: "GET",
        path: "/config",
        handler: || get(config::client::get_config),
    },
    Route {
        method: "GET",
        path: "/categories",
        handler: || get(catalogue::list_categories),
    },
    Route {
        method: "GET",
        path: "/products",
        handler: || get(catalogue::list_products),
    },
    Route {
        method: "GET",
        path: "/products/{id}",
        handler: || get(catalogue::get_product),
    },
    Route {
        method: "GET",
        path: "/credits",
        handler: || get(credits::list_credits),
    },
    Route {
        method: "GET",
        path: "/currencies",
        handler: || get(currencies::list_currencies),
    },
    Route {
        method: "GET",
        path: "/me",
        handler: || get(auth::me::get_me),
    },
    Route {
        method: "PATCH",
        path: "/me",
        handler: || patch(auth::me::patch_me),
    },
];

/// Builds the router with the probes and the request-log middleware.
pub fn app(state: AppState) -> Router {
    ROUTES
        .iter()
        .fold(Router::new(), |router, route| {
            router.route(route.path, (route.handler)())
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
    prepare_with(config, None).await
}

/// [`prepare`] with the key source of the Firebase verifier; `None` uses Google's
/// through the outbound client. Auth stays unconfigured (fail closed) unless both
/// `SIMIAN_FIREBASE_PROJECT_ID` and `SIMIAN_MARKER_KEY` are set.
pub async fn prepare_with(
    config: &Config,
    key_source: Option<Arc<dyn simian_integrations::firebase::KeySource>>,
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
    let auth = build_auth(config, &pool, &flags, key_source);
    Ok(AppState {
        pool,
        db_timeout: config.db_timeout,
        flags,
        auth,
    })
}

fn build_auth(
    config: &Config,
    pool: &PgPool,
    flags: &config::flags::FlagsCache,
    key_source: Option<Arc<dyn simian_integrations::firebase::KeySource>>,
) -> auth::Auth {
    use simian_domain::systems::SystemState;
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
        None => {
            let state: Arc<dyn SystemState> = Arc::new(simian_store::systems::PgSystemState::new(
                pool.clone(),
                config.db_timeout,
            ));
            match simian_integrations::http::OutboundClient::new(Arc::new(flags.clone()), state) {
                Ok(client) => Arc::new(simian_integrations::firebase::GoogleKeySource::new(
                    Arc::new(client),
                )),
                Err(e) => {
                    warn!(event = "auth_not_configured", error_code = e.code());
                    return built;
                }
            }
        }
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
    let body = serde_json::json!({
        "type": "about:blank",
        "title": "Bad Request",
        "status": 400,
        "code": "validation_failed",
        "fields": { field: reason },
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
