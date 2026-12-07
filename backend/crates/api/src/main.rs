//! `simian-api`: runs pending migrations, then serves HTTP.

use std::process::ExitCode;

use simian_api::config::Config;
use tracing::{error, info};

/// Resolves on Ctrl-C or, on Unix, SIGTERM (container stop).
async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = term.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    simian_api::telemetry::init();
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            error!(event = "startup_failed", error_code = e.code());
            return ExitCode::FAILURE;
        }
    };
    let state = match simian_api::prepare(&config).await {
        Ok(s) => s,
        Err(_) => return ExitCode::FAILURE,
    };
    // No handlers yet: stories 7.2 and 9.1 register them.
    let runner = std::sync::Arc::new(simian_api::jobs::Runner::new(
        state.pool.clone(),
        state.db_timeout,
        std::collections::HashMap::new(),
        std::sync::Arc::new(simian_api::jobs::random_jitter),
    ));
    simian_api::jobs::spawn(runner);
    simian_api::config::flags::spawn_reloader(
        state.pool.clone(),
        state.db_timeout,
        state.flags.clone(),
    );
    simian_api::ratelimit::spawn_pruner(state.auth.limiter.clone());
    let listener = match tokio::net::TcpListener::bind(config.bind_addr).await {
        Ok(l) => l,
        Err(_) => {
            error!(event = "startup_failed", error_code = "bind_failed");
            return ExitCode::FAILURE;
        }
    };
    info!(event = "listening");
    let served = axum::serve(listener, simian_api::app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await;
    match served {
        Ok(()) => {
            info!(event = "shutdown");
            ExitCode::SUCCESS
        }
        Err(_) => {
            error!(event = "server_failed", error_code = "serve_failed");
            ExitCode::FAILURE
        }
    }
}
