//! The only outbound HTTP client of the backend and `simian-seed` (S-1, S-4, S-8, C-12,
//! AD-16, ADR 0043). Before any I/O, [`OutboundClient::send`] checks, in this order:
//! the variant's register row is `Approved` (embedded at build time, every
//! environment), its kill switch `systems.<system>.enabled` is on, and the URL is
//! `https` on the variant's pinned host. It then sends with the variant's timeouts,
//! never follows a redirect, uses no proxy and a fixed `User-Agent`, and retries
//! idempotent requests with full-jitter backoff that honours `Retry-After`.
//!
//! Holds, blocks, throttle events and rate limits are story 2-4.

pub mod policy;
pub mod register;
pub mod retry;

#[cfg(test)]
mod qa_tests;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use simian_domain::flags::Flags;
use simian_domain::systems::System;
use tracing::{debug, info, warn};

pub use reqwest::Method;
pub use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

use register::Row;

/// The fixed `User-Agent`. The privacy-page URL is added when story 12-2 publishes the
/// real host.
pub const USER_AGENT: &str = concat!("simian/", env!("CARGO_PKG_VERSION"));

/// Why a call was refused or failed. `code()` is the stable C-B6 code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum OutboundError {
    #[error("external system not approved in the source register")]
    NotApproved,
    #[error("external system switched off")]
    SwitchedOff,
    #[error("url not allowed for this external system")]
    HostNotAllowed,
    #[error("redirect not followed")]
    Redirect,
    #[error("external system asked to wait longer than the in-line limit")]
    Throttled { retry_at: SystemTime },
    #[error("connection to external system failed")]
    Connect,
    #[error("external system timed out")]
    Timeout,
    #[error("outbound transport error")]
    Transport,
}

impl OutboundError {
    pub fn code(&self) -> &'static str {
        match self {
            OutboundError::NotApproved => "outbound_not_approved",
            OutboundError::SwitchedOff => "outbound_switched_off",
            OutboundError::HostNotAllowed => "outbound_host_not_allowed",
            OutboundError::Redirect => "outbound_redirect",
            OutboundError::Throttled { .. } => "outbound_throttled",
            OutboundError::Connect => "outbound_connect",
            OutboundError::Timeout => "outbound_timeout",
            OutboundError::Transport => "outbound_transport",
        }
    }
}

/// A request to one external system.
#[derive(Debug, Clone)]
pub struct OutboundRequest {
    pub system: System,
    pub method: Method,
    pub url: String,
    pub headers: HeaderMap,
    pub body: Option<Vec<u8>>,
    /// Marked idempotent by the caller (for example it carries an idempotency key), so a
    /// non-idempotent method may be retried too.
    pub idempotent: bool,
}

impl OutboundRequest {
    pub fn new(system: System, method: Method, url: impl Into<String>) -> OutboundRequest {
        OutboundRequest {
            system,
            method,
            url: url.into(),
            headers: HeaderMap::new(),
            body: None,
            idempotent: false,
        }
    }

    pub fn get(system: System, url: impl Into<String>) -> OutboundRequest {
        OutboundRequest::new(system, Method::GET, url)
    }

    pub fn post(system: System, url: impl Into<String>) -> OutboundRequest {
        OutboundRequest::new(system, Method::POST, url)
    }

    /// Adds a header. `User-Agent` and `Host` are always replaced by the client's own.
    pub fn header(mut self, name: HeaderName, value: HeaderValue) -> OutboundRequest {
        self.headers.append(name, value);
        self
    }

    pub fn body(mut self, body: Vec<u8>) -> OutboundRequest {
        self.body = Some(body);
        self
    }

    /// Allows retries for a method that is not idempotent by definition.
    pub fn idempotent(mut self) -> OutboundRequest {
        self.idempotent = true;
        self
    }

    fn retry_allowed(&self) -> bool {
        self.idempotent || retry::idempotent(&self.method)
    }
}

/// A response that was not a redirect.
#[derive(Debug, Clone)]
pub struct Response {
    pub status: u16,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

/// How the transport failed before a response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportError {
    Connect,
    Timeout,
    Other,
}

/// Sends one attempt. The client has already checked the request.
pub trait Transport: Send + Sync {
    fn send(
        &self,
        req: &OutboundRequest,
    ) -> impl Future<Output = Result<Response, TransportError>> + Send;
}

/// The kill switches `systems.<system>.enabled` (AD-15).
pub trait Switches: Send + Sync {
    fn enabled(&self, system: System) -> bool;
}

impl Switches for Flags {
    fn enabled(&self, system: System) -> bool {
        self.switch(&system.switch_key())
    }
}

/// The reqwest transport: one client per variant (the connect timeout is per client),
/// each with no redirects, no proxy, the fixed `User-Agent`, rustls (ring) with the
/// webpki roots, and the variant's timeouts.
pub struct ReqwestTransport {
    clients: HashMap<System, reqwest::Client>,
}

impl ReqwestTransport {
    pub fn new() -> Result<ReqwestTransport, OutboundError> {
        // ring keeps the build free of aws-lc and cmake (story 2-3). rustls 0.23.48
        // deprecates it for lacking post-quantum key exchange; classical suites only.
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let roots = rustls::RootCertStore {
            roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
        };
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|_| OutboundError::Transport)?
            .with_root_certificates(roots)
            .with_no_client_auth();
        let mut clients = HashMap::new();
        for &system in System::ALL {
            let p = policy::policy(system);
            let client = reqwest::Client::builder()
                .tls_backend_preconfigured(tls.clone())
                .https_only(true)
                .redirect(reqwest::redirect::Policy::none())
                .no_proxy()
                .user_agent(USER_AGENT)
                .connect_timeout(p.connect_timeout)
                .timeout(p.request_timeout)
                .build()
                .map_err(|_| OutboundError::Transport)?;
            clients.insert(system, client);
        }
        Ok(ReqwestTransport { clients })
    }
}

fn classify(e: &reqwest::Error) -> TransportError {
    if e.is_timeout() {
        TransportError::Timeout
    } else if e.is_connect() {
        TransportError::Connect
    } else {
        TransportError::Other
    }
}

impl Transport for ReqwestTransport {
    async fn send(&self, req: &OutboundRequest) -> Result<Response, TransportError> {
        let client = self.clients.get(&req.system).ok_or(TransportError::Other)?;
        let mut headers = req.headers.clone();
        headers.remove(reqwest::header::USER_AGENT);
        headers.remove(reqwest::header::HOST);
        let mut builder = client
            .request(req.method.clone(), &req.url)
            .headers(headers);
        if let Some(body) = &req.body {
            builder = builder.body(body.clone());
        }
        let resp = builder.send().await.map_err(|e| classify(&e))?;
        let status = resp.status().as_u16();
        let headers = resp.headers().clone();
        let body = resp.bytes().await.map_err(|e| classify(&e))?.to_vec();
        Ok(Response {
            status,
            headers,
            body,
        })
    }
}

/// Jitter in `[0, 1]`; injectable for tests (T-5).
pub type Jitter = Arc<dyn Fn() -> f64 + Send + Sync>;
/// Wall clock, for `Retry-After` dates; injectable for tests (T-5).
pub type Clock = Arc<dyn Fn() -> SystemTime + Send + Sync>;

/// Random jitter from the std hasher's per-instance random keys (no `rand` dependency).
pub fn random_jitter() -> f64 {
    use std::hash::{BuildHasher, Hasher};
    let bits = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    (bits >> 11) as f64 / (1u64 << 53) as f64
}

fn unix_secs(t: SystemTime) -> u64 {
    t.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// The shared outbound client.
pub struct OutboundClient<T: Transport = ReqwestTransport> {
    rows: Cow<'static, [Row]>,
    transport: T,
    switches: Arc<dyn Switches>,
    jitter: Jitter,
    clock: Clock,
}

impl OutboundClient<ReqwestTransport> {
    /// The production client: the embedded register, the reqwest transport, random
    /// jitter and the system clock. There is no way to inject another register outside
    /// `#[cfg(test)]` code.
    pub fn new(switches: Arc<dyn Switches>) -> Result<OutboundClient, OutboundError> {
        Ok(OutboundClient {
            rows: Cow::Borrowed(register::embedded()),
            transport: ReqwestTransport::new()?,
            switches,
            jitter: Arc::new(random_jitter),
            clock: Arc::new(SystemTime::now),
        })
    }
}

impl<T: Transport> OutboundClient<T> {
    #[cfg(test)]
    pub(crate) fn with_parts(
        rows: Vec<Row>,
        transport: T,
        switches: Arc<dyn Switches>,
        jitter: Jitter,
        clock: Clock,
    ) -> OutboundClient<T> {
        OutboundClient {
            rows: Cow::Owned(rows),
            transport,
            switches,
            jitter,
            clock,
        }
    }

    #[cfg(test)]
    pub(crate) fn transport(&self) -> &T {
        &self.transport
    }

    /// The checks that run before any I/O: register, switch, URL.
    fn check(&self, req: &OutboundRequest) -> Result<(), OutboundError> {
        let name = req.system.name();
        let row = register::find(&self.rows, name)
            .filter(|r| r.approved())
            .ok_or(OutboundError::NotApproved)?;
        if !self.switches.enabled(req.system) {
            return Err(OutboundError::SwitchedOff);
        }
        if !policy::check_url(&policy::policy(req.system), &row.domain, &req.url) {
            return Err(OutboundError::HostNotAllowed);
        }
        Ok(())
    }

    /// Sends `req`, retrying as the rules allow. A non-redirect response, even an error
    /// status, is `Ok` once no further attempt is made.
    pub async fn send(&self, req: OutboundRequest) -> Result<Response, OutboundError> {
        let system = req.system.name();
        if let Err(e) = self.check(&req) {
            warn!(event = "outbound_refused", system, error_code = e.code());
            return Err(e);
        }
        let retry_allowed = req.retry_allowed();
        let mut attempt: u32 = 1;
        loop {
            let more = retry_allowed && attempt < retry::MAX_ATTEMPTS;
            let wait = match self.transport.send(&req).await {
                Ok(resp) if (300..400).contains(&resp.status) => {
                    let e = OutboundError::Redirect;
                    warn!(
                        event = "outbound_failed",
                        system,
                        attempt,
                        status = resp.status,
                        error_code = e.code()
                    );
                    return Err(e);
                }
                Ok(resp) => {
                    let retry_after = if matches!(resp.status, 429 | 503) {
                        resp.headers
                            .get(reqwest::header::RETRY_AFTER)
                            .and_then(|v| v.to_str().ok())
                            .and_then(|v| retry::parse_retry_after(v, (self.clock)()))
                    } else {
                        None
                    };
                    if let Some(ra) = retry_after.filter(|ra| *ra > retry::MAX_INLINE_WAIT) {
                        let e = OutboundError::Throttled {
                            retry_at: (self.clock)() + ra,
                        };
                        warn!(
                            event = "outbound_throttled",
                            system,
                            attempt,
                            status = resp.status,
                            error_code = e.code(),
                            retry_at = unix_secs((self.clock)() + ra)
                        );
                        return Err(e);
                    }
                    if !(more && retry::retryable(resp.status)) {
                        debug!(
                            event = "outbound_response",
                            system,
                            attempt,
                            status = resp.status
                        );
                        return Ok(resp);
                    }
                    let wait = retry::backoff(attempt, (self.jitter)())
                        .max(retry_after.unwrap_or(Duration::ZERO));
                    info!(
                        event = "outbound_retry",
                        system,
                        attempt,
                        status = resp.status,
                        retry_at = unix_secs((self.clock)() + wait)
                    );
                    wait
                }
                Err(te) => {
                    let e = match te {
                        TransportError::Connect => OutboundError::Connect,
                        TransportError::Timeout => OutboundError::Timeout,
                        TransportError::Other => OutboundError::Transport,
                    };
                    if !(more && te != TransportError::Other) {
                        warn!(
                            event = "outbound_failed",
                            system,
                            attempt,
                            error_code = e.code()
                        );
                        return Err(e);
                    }
                    let wait = retry::backoff(attempt, (self.jitter)());
                    info!(
                        event = "outbound_retry",
                        system,
                        attempt,
                        error_code = e.code(),
                        retry_at = unix_secs((self.clock)() + wait)
                    );
                    wait
                }
            };
            tokio::time::sleep(wait).await;
            attempt += 1;
        }
    }
}
