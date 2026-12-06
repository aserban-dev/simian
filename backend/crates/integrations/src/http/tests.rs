//! Story 2-3 tests: one per I/O-matrix row with a fake transport, paused tokio time and
//! fixed jitter (T-5), plus the C-9 log check, the register build test and the
//! HTTP-client lint (AC-1..AC-5).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use simian_domain::flags::Flags;
use simian_domain::systems::{
    BlockReason, BoxFuture, StateError, System, SystemState, SystemStatus, should_block,
};
use tokio::time::Instant;

use super::policy::{self, Pin};
use super::register::{self, Row};
use super::retry;
use super::*;

/// Fixed wall clock for `Retry-After` dates.
fn t0() -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000)
}

#[derive(Default)]
struct FakeTransport {
    script: Mutex<VecDeque<Result<Response, TransportError>>>,
    calls: Mutex<u32>,
}

impl FakeTransport {
    fn new(script: Vec<Result<Response, TransportError>>) -> FakeTransport {
        FakeTransport {
            script: Mutex::new(script.into()),
            calls: Mutex::new(0),
        }
    }
    fn calls(&self) -> u32 {
        *self.calls.lock().unwrap()
    }
}

impl Transport for FakeTransport {
    async fn send(&self, _req: &OutboundRequest) -> Result<Response, TransportError> {
        *self.calls.lock().unwrap() += 1;
        self.script
            .lock()
            .unwrap()
            .pop_front()
            .expect("transport called more often than scripted")
    }
}

/// In-memory [`SystemState`] on tokio's (paused) clock. `down` makes every call fail.
#[derive(Default)]
pub(crate) struct FakeState {
    inner: Mutex<FakeInner>,
}

#[derive(Default)]
struct FakeInner {
    holds: std::collections::HashMap<System, (Instant, bool)>,
    blocks: std::collections::HashMap<System, BlockReason>,
    events: Vec<(System, Instant)>,
    down: bool,
    status_reads: u32,
}

impl FakeState {
    pub(crate) fn set_down(&self) {
        self.inner.lock().unwrap().down = true;
    }
    fn block_of(&self, s: System) -> Option<BlockReason> {
        self.inner.lock().unwrap().blocks.get(&s).copied()
    }
    fn hold_of(&self, s: System) -> Option<(Instant, bool)> {
        self.inner.lock().unwrap().holds.get(&s).copied()
    }
    fn events_of(&self, s: System) -> usize {
        self.inner
            .lock()
            .unwrap()
            .events
            .iter()
            .filter(|(x, _)| *x == s)
            .count()
    }
    fn add_events(&self, s: System, n: usize) {
        let mut i = self.inner.lock().unwrap();
        for _ in 0..n {
            i.events.push((s, Instant::now()));
        }
    }
    fn set_hold(&self, s: System, left: Duration) {
        self.inner
            .lock()
            .unwrap()
            .holds
            .insert(s, (Instant::now() + left, left > retry::MAX_INLINE_WAIT));
    }
    fn set_block(&self, s: System, r: BlockReason) {
        self.inner.lock().unwrap().blocks.insert(s, r);
    }
    fn status_reads(&self) -> u32 {
        self.inner.lock().unwrap().status_reads
    }
}

impl SystemState for FakeState {
    fn status(&self, system: System) -> BoxFuture<'_, Result<SystemStatus, StateError>> {
        Box::pin(async move {
            let mut i = self.inner.lock().unwrap();
            if i.down {
                return Err(StateError);
            }
            i.status_reads += 1;
            let now = Instant::now();
            Ok(SystemStatus {
                blocked: i.blocks.get(&system).copied(),
                hold_remaining: i
                    .holds
                    .get(&system)
                    .filter(|(until, _)| *until > now)
                    .map(|(until, _)| *until - now),
            })
        })
    }

    fn hold(
        &self,
        system: System,
        wait: Duration,
        long: bool,
    ) -> BoxFuture<'_, Result<Duration, StateError>> {
        Box::pin(async move {
            let mut i = self.inner.lock().unwrap();
            if i.down {
                return Err(StateError);
            }
            let now = Instant::now();
            let new = now + wait;
            let entry = match i.holds.get(&system).copied() {
                Some((until, l)) if until > now => (until.max(new), l || long),
                _ => (new, long),
            };
            i.holds.insert(system, entry);
            Ok(entry.0 - now)
        })
    }

    fn record_throttle_event(&self, system: System) -> BoxFuture<'_, Result<u32, StateError>> {
        Box::pin(async move {
            let mut i = self.inner.lock().unwrap();
            if i.down {
                return Err(StateError);
            }
            let now = Instant::now();
            i.events.push((system, now));
            let n = i
                .events
                .iter()
                .filter(|(s, at)| {
                    *s == system && now - *at <= simian_domain::systems::THROTTLE_WINDOW
                })
                .count();
            Ok(n as u32)
        })
    }

    fn block(&self, system: System, reason: BlockReason) -> BoxFuture<'_, Result<(), StateError>> {
        Box::pin(async move {
            let mut i = self.inner.lock().unwrap();
            if i.down {
                return Err(StateError);
            }
            i.blocks.entry(system).or_insert(reason);
            Ok(())
        })
    }
}

fn resp(status: u16) -> Result<Response, TransportError> {
    Ok(Response {
        status,
        headers: HeaderMap::new(),
        body: Vec::new(),
    })
}

fn resp_retry_after(status: u16, value: &str) -> Result<Response, TransportError> {
    let mut headers = HeaderMap::new();
    headers.insert(
        reqwest::header::RETRY_AFTER,
        HeaderValue::from_str(value).unwrap(),
    );
    Ok(Response {
        status,
        headers,
        body: Vec::new(),
    })
}

fn row(system: &str, domain: &str, status: &str) -> Row {
    Row {
        system: system.into(),
        domain: domain.into(),
        status: status.into(),
    }
}

fn approved_rows() -> Vec<Row> {
    vec![
        row("fcm", "fcm.googleapis.com", "Approved 2026-12-01"),
        row("firebase_jwks", "googleapis.com", "Approved 2026-12-01"),
        row("pixabay", "pixabay.com", "Approved 2026-12-01"),
        row(
            "r2_upload",
            "r2.cloudflarestorage.com",
            "Approved 2026-12-01",
        ),
        row("cdn_public", "cdn.simian.example", "Approved 2026-12-01"),
        row("geocoding", "maps.googleapis.com", "Proposed"),
    ]
}

fn client_with(
    rows: Vec<Row>,
    flags: Flags,
    jitter: f64,
    script: Vec<Result<Response, TransportError>>,
) -> OutboundClient<FakeTransport> {
    client_state(rows, flags, jitter, script, Arc::new(FakeState::default()))
}

fn client_state(
    rows: Vec<Row>,
    flags: Flags,
    jitter: f64,
    script: Vec<Result<Response, TransportError>>,
    state: Arc<FakeState>,
) -> OutboundClient<FakeTransport> {
    OutboundClient::with_parts(
        rows,
        FakeTransport::new(script),
        Arc::new(flags),
        state,
        Arc::new(move || jitter),
        Arc::new(t0),
    )
}

fn client(
    jitter: f64,
    script: Vec<Result<Response, TransportError>>,
) -> OutboundClient<FakeTransport> {
    client_with(approved_rows(), Flags::default(), jitter, script)
}

const FCM: &str = "https://fcm.googleapis.com/v1/projects/p/messages:send";

// ---- AC-1 (approval) and AC-2 (switch, URL): checked before any I/O ----

#[tokio::test(start_paused = true)]
async fn story_2_3_ac1_approved_on_good_url_200_is_one_attempt() {
    let c = client(1.0, vec![resp(200)]);
    let r = c
        .send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap();
    assert_eq!(r.status, 200);
    assert_eq!(c.transport().calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac1_missing_or_proposed_row_is_refused_without_io() {
    let c = client(1.0, vec![]);
    let missing = OutboundRequest::get(System::Openverse, "https://api.openverse.org/v1/images");
    assert_eq!(
        c.send(missing).await.unwrap_err(),
        OutboundError::NotApproved
    );
    let proposed = OutboundRequest::get(System::Geocoding, "https://maps.googleapis.com/x");
    assert_eq!(
        c.send(proposed).await.unwrap_err(),
        OutboundError::NotApproved
    );
    let retired = client_with(
        vec![row("fcm", "fcm.googleapis.com", "Retired 2026-12-01")],
        Flags::default(),
        1.0,
        vec![],
    );
    assert_eq!(
        retired
            .send(OutboundRequest::get(System::Fcm, FCM))
            .await
            .unwrap_err(),
        OutboundError::NotApproved
    );
    assert_eq!(c.transport().calls(), 0);
    assert_eq!(retired.transport().calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac2_switch_off_is_refused_without_io() {
    let (flags, dropped) = Flags::from_rows([(
        "systems.fcm.enabled".to_string(),
        serde_json::Value::Bool(false),
    )]);
    assert_eq!(dropped, 0);
    let c = client_with(approved_rows(), flags, 1.0, vec![]);
    assert_eq!(
        c.send(OutboundRequest::get(System::Fcm, FCM))
            .await
            .unwrap_err(),
        OutboundError::SwitchedOff
    );
    assert_eq!(c.transport().calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac2_bad_urls_are_refused_without_io() {
    let c = client(1.0, vec![]);
    for (system, url) in [
        (System::Fcm, "http://fcm.googleapis.com/v1"),
        (System::Fcm, "https://evil.example/v1"),
        (System::Fcm, "https://a.fcm.googleapis.com/v1"),
        (System::Fcm, "https://fcm.googleapis.com:8443/v1"),
        (System::Fcm, "https://user:pw@fcm.googleapis.com/v1"),
        (System::Fcm, "https://user@fcm.googleapis.com/v1"),
        (System::Fcm, "https://fcm.googleapis.com.evil.example/v1"),
        (System::Fcm, "https://142.250.0.1/v1"),
        (System::Fcm, "not a url"),
        (System::FirebaseJwks, "https://oauth2.googleapis.com/token"),
        (System::FirebaseJwks, "https://googleapis.com/x"),
        (System::CdnPublic, "https://x.cdn.simian.example/a.webp"),
        (System::Pixabay, "https://pixabay.com.evil.example/a.jpg"),
        (System::Pixabay, "https://notpixabay.com/a.jpg"),
    ] {
        assert_eq!(
            c.send(OutboundRequest::get(system, url)).await.unwrap_err(),
            OutboundError::HostNotAllowed,
            "{url}"
        );
    }
    assert_eq!(c.transport().calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac2_subdomains_only_for_image_sources_and_r2_upload() {
    let c = client(
        1.0,
        vec![resp(200), resp(200), resp(200), resp(200), resp(200)],
    );
    for (system, url) in [
        (System::Pixabay, "https://cdn.pixabay.com/photo/a.jpg"),
        (System::Pixabay, "https://pixabay.com/api/"),
        (
            System::R2Upload,
            "https://acct.r2.cloudflarestorage.com/bucket/a",
        ),
        (System::CdnPublic, "https://cdn.simian.example/a.webp"),
        (
            System::FirebaseJwks,
            "https://www.googleapis.com/robot/v1/metadata",
        ),
    ] {
        let r = c.send(OutboundRequest::get(system, url)).await;
        assert_eq!(r.unwrap().status, 200, "{url}");
    }
    assert_eq!(c.transport().calls(), 5);
}

// ---- AC-3: retries and backoff ----

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_503_then_200_waits_the_backoff() {
    let c = client(1.0, vec![resp(503), resp(200)]);
    let start = Instant::now();
    let r = c
        .send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap();
    assert_eq!(r.status, 200);
    assert_eq!(c.transport().calls(), 2);
    assert_eq!(start.elapsed(), retry::backoff(1, 1.0));
    assert_eq!(start.elapsed(), Duration::from_millis(500));
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_503_four_times_returns_the_last_response() {
    let c = client(1.0, vec![resp(503), resp(503), resp(503), resp(503)]);
    let start = Instant::now();
    let r = c
        .send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap();
    assert_eq!(r.status, 503);
    assert_eq!(c.transport().calls(), 4);
    assert_eq!(start.elapsed(), Duration::from_millis(500 + 1000 + 2000));
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_post_not_marked_idempotent_is_not_retried() {
    let c = client(1.0, vec![resp(500)]);
    let r = c
        .send(OutboundRequest::post(System::Fcm, FCM))
        .await
        .unwrap();
    assert_eq!(r.status, 500);
    assert_eq!(c.transport().calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_post_marked_idempotent_is_retried() {
    let c = client(0.0, vec![resp(502), resp(201)]);
    let r = c
        .send(OutboundRequest::post(System::Fcm, FCM).idempotent())
        .await
        .unwrap();
    assert_eq!(r.status, 201);
    assert_eq!(c.transport().calls(), 2);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_non_retryable_status_is_returned_at_once() {
    let c = client(1.0, vec![resp(404)]);
    let r = c
        .send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap();
    assert_eq!(r.status, 404);
    assert_eq!(c.transport().calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_retry_after_seconds_is_honoured() {
    let c = client(0.0, vec![resp_retry_after(429, "10"), resp(200)]);
    let start = Instant::now();
    let r = c
        .send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap();
    assert_eq!(r.status, 200);
    assert_eq!(start.elapsed(), Duration::from_secs(10));
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_retry_after_http_date_is_honoured() {
    let date = httpdate::fmt_http_date(t0() + Duration::from_secs(10));
    let c = client(0.0, vec![resp_retry_after(429, &date), resp(200)]);
    let start = Instant::now();
    let r = c
        .send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap();
    assert_eq!(r.status, 200);
    assert_eq!(start.elapsed(), Duration::from_secs(10));
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_backoff_wins_over_a_shorter_retry_after() {
    let c = client(
        1.0,
        vec![resp(503), resp(503), resp_retry_after(503, "1"), resp(200)],
    );
    let start = Instant::now();
    c.send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap();
    // 500 ms, 1 s, then max(1 s, 2 s).
    assert_eq!(start.elapsed(), Duration::from_millis(3500));
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_retry_after_over_60s_is_throttled_without_another_attempt() {
    let c = client(0.0, vec![resp_retry_after(429, "61")]);
    let start = Instant::now();
    let e = c
        .send(OutboundRequest::get(System::Fcm, FCM))
        .await
        .unwrap_err();
    assert_eq!(
        e,
        OutboundError::Throttled {
            retry_at: t0() + Duration::from_secs(61)
        }
    );
    assert_eq!(c.transport().calls(), 1);
    assert_eq!(start.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac4_redirect_is_not_followed() {
    for status in [301, 302, 307, 308] {
        let c = client(1.0, vec![resp(status)]);
        let e = c
            .send(OutboundRequest::get(System::Fcm, FCM))
            .await
            .unwrap_err();
        assert_eq!(e, OutboundError::Redirect);
        assert_eq!(c.transport().calls(), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac3_connect_error_and_timeout_every_attempt() {
    for (te, oe) in [
        (TransportError::Connect, OutboundError::Connect),
        (TransportError::Timeout, OutboundError::Timeout),
    ] {
        let c = client(1.0, vec![Err(te); 4]);
        let e = c
            .send(OutboundRequest::get(System::Fcm, FCM))
            .await
            .unwrap_err();
        assert_eq!(e, oe);
        assert_eq!(c.transport().calls(), 4);
    }
    let c = client(1.0, vec![Err(TransportError::Connect)]);
    let e = c
        .send(OutboundRequest::post(System::Fcm, FCM))
        .await
        .unwrap_err();
    assert_eq!(e, OutboundError::Connect);
    assert_eq!(c.transport().calls(), 1, "POST is not retried");
}

#[test]
fn story_2_3_ac3_backoff_rules() {
    assert_eq!(retry::backoff(1, 1.0), Duration::from_millis(500));
    assert_eq!(retry::backoff(2, 1.0), Duration::from_secs(1));
    assert_eq!(retry::backoff(7, 1.0), Duration::from_secs(30));
    assert_eq!(retry::backoff(100, 1.0), Duration::from_secs(30));
    assert_eq!(retry::backoff(3, 0.5), Duration::from_secs(1));
    assert_eq!(retry::backoff(3, 0.0), Duration::ZERO);
    assert_eq!(retry::backoff(1, 7.0), Duration::from_millis(500));
    for s in [408, 429, 500, 502, 503, 504] {
        assert!(retry::retryable(s), "{s}");
    }
    for s in [200, 400, 401, 403, 404, 451, 501, 505] {
        assert!(!retry::retryable(s), "{s}");
    }
    for m in [
        Method::GET,
        Method::HEAD,
        Method::PUT,
        Method::DELETE,
        Method::OPTIONS,
    ] {
        assert!(retry::idempotent(&m), "{m}");
    }
    for m in [Method::POST, Method::PATCH] {
        assert!(!retry::idempotent(&m), "{m}");
    }
    assert_eq!(
        retry::parse_retry_after(" 10 ", t0()),
        Some(Duration::from_secs(10))
    );
    let past = httpdate::fmt_http_date(t0() - Duration::from_secs(5));
    assert_eq!(retry::parse_retry_after(&past, t0()), Some(Duration::ZERO));
    assert_eq!(retry::parse_retry_after("soon", t0()), None);
}

// ---- AC-3: every variant has a finite policy; AC-5: dev variants; AC-2: build test ----

#[test]
fn story_2_3_ac3_every_variant_has_finite_timeouts() {
    for &s in System::ALL {
        let p = policy::policy(s);
        assert!(p.connect_timeout > Duration::ZERO && p.connect_timeout <= Duration::from_secs(60));
        assert!(p.request_timeout > Duration::ZERO && p.request_timeout <= Duration::from_secs(60));
        assert!(p.connect_timeout <= p.request_timeout, "{}", s.name());
    }
    assert_eq!(
        policy::policy(System::Pixabay).request_timeout,
        policy::IMAGE_TIMEOUT
    );
    assert_eq!(
        policy::policy(System::Fcm).request_timeout,
        policy::REQUEST_TIMEOUT
    );
}

#[cfg(feature = "dev-sources")]
#[test]
fn story_2_3_ac5_dev_sources_have_policies_and_switch_keys() {
    for s in [System::Dummyjson, System::Fakestoreapi, System::LoremPicsum] {
        let _ = policy::policy(s);
        assert!(simian_domain::flags::keys().contains(&s.switch_key()));
    }
}

/// Build test (ADR 0043 item 2): each embedded row that names a variant has a pinned
/// host within its `Domain`.
#[test]
fn story_2_3_ac2_embedded_rows_contain_their_pinned_hosts() {
    for r in register::embedded() {
        let Some(&s) = System::ALL.iter().find(|s| s.name() == r.system) else {
            continue;
        };
        if let Pin::Host(host) = policy::policy(s).pin {
            assert!(
                policy::within(host, &r.domain),
                "{} pins {host} outside its row's domain {}",
                r.system,
                r.domain
            );
        }
    }
}

#[test]
fn story_2_3_ac1_register_parser_reads_system_domain_status() {
    let text = "\
## How
| System | Domain | Status |
|---|---|---|
| fcm | other.example | Approved 2026-01-01 |
## External systems
| System | Domain | Status | Purpose |
|---|---|---|---|
| `fcm` | **FCM.googleapis.com** | `Approved 2026-12-01` | push |
| geocoding | maps.googleapis.com | Proposed | maps |
| pixabay | pixabay.com | approved | images |
## Notes
| x | y | Approved |
";
    let rows = register::parse(text);
    assert_eq!(
        rows,
        vec![
            row("fcm", "fcm.googleapis.com", "Approved 2026-12-01"),
            row("geocoding", "maps.googleapis.com", "Proposed"),
            row("pixabay", "pixabay.com", "approved"),
        ]
    );
    assert!(rows[0].approved() && !rows[1].approved() && rows[2].approved());
    assert!(!row("x", "x", "Approvedish").approved());
    assert!(register::parse("").is_empty());
}

#[test]
fn story_2_3_ac1_production_client_uses_the_embedded_register() {
    let c =
        OutboundClient::new(Arc::new(Flags::default()), Arc::new(FakeState::default())).unwrap();
    assert_eq!(&*c.rows, register::embedded());
    assert!(USER_AGENT.starts_with("simian/"));
}

// ---- AC-4: logs carry only C-9 fields ----

#[derive(Clone, Default)]
struct FieldNames(Arc<Mutex<Vec<String>>>);

struct Visitor<'a>(&'a mut Vec<String>);

impl tracing::field::Visit for Visitor<'_> {
    fn record_debug(&mut self, field: &tracing::field::Field, _: &dyn std::fmt::Debug) {
        self.0.push(field.name().to_string());
    }
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for FieldNames {
    fn on_event(&self, event: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
        let mut names = Vec::new();
        event.record(&mut Visitor(&mut names));
        self.0.lock().unwrap().extend(names);
    }
}

#[tokio::test(start_paused = true)]
async fn story_2_3_ac4_logs_use_only_c9_fields() {
    use tracing_subscriber::layer::SubscriberExt;
    let names = FieldNames::default();
    let subscriber = tracing_subscriber::registry().with(names.clone());
    let _guard = tracing::subscriber::set_default(subscriber);
    let c = client(
        1.0,
        vec![
            resp(503),
            Err(TransportError::Timeout),
            resp_retry_after(429, "120"),
            resp(302),
        ],
    );
    let _ = c.send(OutboundRequest::get(System::Fcm, FCM)).await;
    let _ = c.send(OutboundRequest::get(System::Fcm, FCM)).await;
    let _ = c
        .send(OutboundRequest::get(System::Openverse, "https://x.example"))
        .await;
    let _ = c
        .send(OutboundRequest::get(
            System::Fcm,
            "http://fcm.googleapis.com",
        ))
        .await;
    let seen = names.0.lock().unwrap().clone();
    assert!(seen.contains(&"retry_at".to_string()));
    const C9: [&str; 6] = [
        "event",
        "system",
        "attempt",
        "status",
        "error_code",
        "retry_at",
    ];
    for name in &seen {
        assert!(C9.contains(&name.as_str()), "field {name} is not C-9");
    }
}

// ---- AC-5: the only HTTP client constructor ----

const FORBIDDEN: [&str; 5] = [
    "reqwest::",
    "hyper::client",
    "hyper_util::client",
    "ureq",
    "isahc",
];

fn names_forbidden(text: &str, patterns: &[&str]) -> Option<String> {
    for p in patterns {
        let mut from = 0;
        while let Some(i) = text[from..].find(p) {
            let at = from + i;
            let before = text[..at].chars().next_back();
            let after = text[at + p.len()..].chars().next();
            let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
            if !word(before) && (p.ends_with("::") || !word(after)) {
                return Some(p.to_string());
            }
            from = at + p.len();
        }
    }
    None
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                walk(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

#[test]
fn story_2_3_ac5_lint_detects_forbidden_names() {
    assert!(names_forbidden("let c = reqwest::Client::new();", &FORBIDDEN).is_some());
    assert!(names_forbidden("use ureq;", &FORBIDDEN).is_some());
    assert!(names_forbidden("isahc = \"1\"", &FORBIDDEN).is_some());
    assert!(names_forbidden("hyper_util::client::legacy::Client", &FORBIDDEN).is_some());
    assert!(names_forbidden("let measure_q = 1; // requests", &FORBIDDEN).is_none());
}

#[test]
fn story_2_3_ac5_no_http_client_outside_integrations_http() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir");
    let allowed = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("http");
    let mut files = Vec::new();
    walk(crates, &mut files);
    let mut offenders = Vec::new();
    let mut scanned = 0;
    for f in files {
        let name = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let text = match name {
            n if n.ends_with(".rs") => {
                if f.starts_with(&allowed) {
                    continue;
                }
                std::fs::read_to_string(&f).unwrap()
            }
            "Cargo.toml" => {
                // Only `simian-integrations` may depend on an HTTP client crate.
                if f.parent() == Some(Path::new(env!("CARGO_MANIFEST_DIR"))) {
                    continue;
                }
                let t = std::fs::read_to_string(&f).unwrap();
                if let Some(p) = names_forbidden(
                    &t,
                    &["reqwest", "hyper-util", "hyper_util", "ureq", "isahc"],
                ) {
                    offenders.push(format!("{}: {p}", f.display()));
                }
                scanned += 1;
                continue;
            }
            _ => continue,
        };
        scanned += 1;
        if let Some(p) = names_forbidden(&text, &FORBIDDEN) {
            offenders.push(format!("{}: {p}", f.display()));
        }
    }
    assert!(scanned > 10, "the lint found too few files to scan");
    assert!(
        offenders.is_empty(),
        "HTTP client outside integrations/src/http: {offenders:?}"
    );
}

// ---- Story 2-4: holds, throttle events and blocks (AC-1, AC-2) ----

fn with_state(
    script: Vec<Result<Response, TransportError>>,
) -> (OutboundClient<FakeTransport>, Arc<FakeState>) {
    let state = Arc::new(FakeState::default());
    let c = client_state(
        approved_rows(),
        Flags::default(),
        1.0,
        script,
        state.clone(),
    );
    (c, state)
}

fn fcm() -> OutboundRequest {
    OutboundRequest::get(System::Fcm, FCM)
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac1_short_hold_is_waited_in_line_then_sent() {
    let (c, state) = with_state(vec![resp(200)]);
    state.set_hold(System::Fcm, Duration::from_secs(20));
    let start = Instant::now();
    let r = c.send(fcm()).await.unwrap();
    assert_eq!(r.status, 200);
    assert_eq!(start.elapsed(), Duration::from_secs(20));
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac1_long_hold_returns_throttled_without_io() {
    let (c, state) = with_state(vec![]);
    state.set_hold(System::Fcm, Duration::from_secs(90));
    let e = c.send(fcm()).await.unwrap_err();
    assert_eq!(
        e,
        OutboundError::Throttled {
            retry_at: t0() + Duration::from_secs(90)
        }
    );
    assert_eq!(c.transport().calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac2_blocked_system_is_refused_without_io() {
    let (c, state) = with_state(vec![]);
    state.set_block(System::Fcm, BlockReason::Http403);
    assert_eq!(c.send(fcm()).await.unwrap_err(), OutboundError::Blocked);
    assert_eq!(c.transport().calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac2_state_is_read_on_every_send() {
    let (c, state) = with_state(vec![resp(200), resp(200)]);
    c.send(fcm()).await.unwrap();
    state.set_block(System::Fcm, BlockReason::Http451);
    assert_eq!(c.send(fcm()).await.unwrap_err(), OutboundError::Blocked);
    assert_eq!(state.status_reads(), 2);
    assert_eq!(c.transport().calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac2_state_down_refuses_the_call() {
    let (c, state) = with_state(vec![]);
    state.set_down();
    let e = c.send(fcm()).await.unwrap_err();
    assert_eq!(e, OutboundError::StateUnavailable);
    assert_eq!(e.code(), "outbound_state_unavailable");
    assert_eq!(c.transport().calls(), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac1_short_retry_after_sets_hold_waits_and_retries() {
    let (c, state) = with_state(vec![resp_retry_after(429, "10"), resp(200)]);
    let start = Instant::now();
    let r = c.send(fcm()).await.unwrap();
    assert_eq!(r.status, 200);
    assert_eq!(start.elapsed(), Duration::from_secs(10));
    assert!(state.hold_of(System::Fcm).is_some());
    assert_eq!(state.events_of(System::Fcm), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac1_long_retry_after_sets_hold_records_event_and_throttles() {
    let (c, state) = with_state(vec![resp_retry_after(503, "120")]);
    let e = c.send(fcm()).await.unwrap_err();
    assert_eq!(
        e,
        OutboundError::Throttled {
            retry_at: t0() + Duration::from_secs(120)
        }
    );
    let (until, long) = state.hold_of(System::Fcm).unwrap();
    assert!(long);
    assert_eq!(until - Instant::now(), Duration::from_secs(120));
    assert_eq!(state.events_of(System::Fcm), 1);
    assert_eq!(c.transport().calls(), 1);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac1_429_outlasting_retries_holds_and_records_an_event() {
    let (c, state) = with_state(vec![resp(429), resp(429), resp(429), resp(429)]);
    let e = c.send(fcm()).await.unwrap_err();
    assert!(matches!(e, OutboundError::Throttled { .. }));
    assert!(state.hold_of(System::Fcm).is_some());
    assert_eq!(state.events_of(System::Fcm), 1);
    assert_eq!(c.transport().calls(), 4);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac1_503_outlasting_retries_holds_without_event_and_returns_response() {
    let (c, state) = with_state(vec![resp(503), resp(503), resp(503), resp(503)]);
    let r = c.send(fcm()).await.unwrap();
    assert_eq!(r.status, 503);
    assert!(state.hold_of(System::Fcm).is_some());
    assert_eq!(state.events_of(System::Fcm), 0);
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac2_third_throttle_event_in_the_window_blocks() {
    let (c, state) = with_state(vec![resp_retry_after(429, "120")]);
    state.add_events(System::Fcm, 2);
    let e = c.send(fcm()).await.unwrap_err();
    assert_eq!(e, OutboundError::Blocked);
    assert_eq!(
        state.block_of(System::Fcm),
        Some(BlockReason::ThrottleRepeated)
    );
    assert!(should_block(3));
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac2_403_and_451_block_with_their_reason() {
    for (status, reason) in [(403, BlockReason::Http403), (451, BlockReason::Http451)] {
        let (c, state) = with_state(vec![resp(status)]);
        assert_eq!(c.send(fcm()).await.unwrap_err(), OutboundError::Blocked);
        assert_eq!(state.block_of(System::Fcm), Some(reason));
        assert_eq!(c.send(fcm()).await.unwrap_err(), OutboundError::Blocked);
        assert_eq!(c.transport().calls(), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn story_2_4_ac2_401_blocks_only_the_credential_exchange() {
    let mut rows = approved_rows();
    rows.push(row(
        "google_oauth_token",
        "googleapis.com",
        "Approved 2026-12-01",
    ));
    let state = Arc::new(FakeState::default());
    let c = client_state(
        rows,
        Flags::default(),
        1.0,
        vec![resp(401), resp(401)],
        state.clone(),
    );
    let oauth = OutboundRequest::post(
        System::GoogleOauthToken,
        "https://oauth2.googleapis.com/token",
    );
    assert_eq!(c.send(oauth).await.unwrap_err(), OutboundError::Blocked);
    assert_eq!(
        state.block_of(System::GoogleOauthToken),
        Some(BlockReason::CredentialRejected)
    );
    let r = c.send(fcm()).await.unwrap();
    assert_eq!(r.status, 401);
    assert_eq!(state.block_of(System::Fcm), None);
}

#[test]
fn story_2_4_ac2_only_the_oauth_token_system_is_a_credential_exchange() {
    for &s in System::ALL {
        assert_eq!(
            policy::credential_exchange(s),
            s == System::GoogleOauthToken
        );
    }
}
