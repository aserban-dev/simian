//! Story 4-4 (FR-55, AD-14, ADR 0039): per-user token buckets behind `AuthUser`.
//! Every row of the story's I/O matrix over HTTP, with an in-memory key source and
//! account store, a dead pool and a fake monotonic clock (T-5): no database, no sleeps.
//! `/orders` and the review writes are still pending (C-B7), so their classification is
//! tested through a test-only router whose handlers take `AuthUser`.

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::{get, post, put};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use simian_api::auth::{Auth, AuthUser};
use simian_api::config::flags::FlagsCache;
use simian_api::ratelimit::{MonoClock, UserLimiter};
use simian_api::{AppState, app};
use simian_domain::account::{
    AccountFuture, AccountStore, PreferencesPatch, ProviderProfile, User,
};
use simian_domain::flags::Flags;
use support::auth::*;
use tower::ServiceExt;

/// `MemoryAccounts` that counts `provision` calls (the extractor's only DB work).
#[derive(Default)]
struct Counting {
    inner: MemoryAccounts,
    provisions: AtomicUsize,
}

impl AccountStore for Counting {
    fn provision<'a>(
        &'a self,
        uid: &'a str,
        marker: &'a [u8; 32],
        profile: &'a ProviderProfile,
    ) -> AccountFuture<'a, User> {
        self.provisions.fetch_add(1, Ordering::SeqCst);
        self.inner.provision(uid, marker, profile)
    }

    fn update_preferences<'a>(
        &'a self,
        user_id: [u8; 16],
        patch: &'a PreferencesPatch,
    ) -> AccountFuture<'a, User> {
        self.inner.update_preferences(user_id, patch)
    }
}

struct Harness {
    state: AppState,
    clock: Arc<AtomicU64>,
    accounts: Arc<Counting>,
}

impl Harness {
    fn new(flags: &[(&str, i64)]) -> Harness {
        let clock = Arc::new(AtomicU64::new(0));
        let nanos = clock.clone();
        let limiter = UserLimiter::new(MonoClock::new(move || {
            Duration::from_nanos(nanos.load(Ordering::SeqCst))
        }));
        let accounts = Arc::new(Counting::default());
        let (flags, dropped) =
            Flags::from_rows(flags.iter().map(|(k, v)| (k.to_string(), json!(v))));
        assert_eq!(dropped, 0);
        let mut state = state(
            dead_pool(),
            Auth {
                limiter: Arc::new(limiter),
                ..auth(source(), accounts.clone())
            },
        );
        state.flags = FlagsCache::new(flags);
        Harness {
            state,
            clock,
            accounts,
        }
    }

    fn advance(&self, by: Duration) {
        self.clock
            .fetch_add(u64::try_from(by.as_nanos()).unwrap(), Ordering::SeqCst);
    }

    fn provisions(&self) -> usize {
        self.accounts.provisions.load(Ordering::SeqCst)
    }
}

struct Sent {
    reply: Reply,
    retry_after: Option<String>,
}

async fn send(router: Router, method: &str, uri: &str, token: Option<&str>) -> Sent {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let response = router
        .oneshot(req.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .map(|v| v.to_str().unwrap().to_owned())
    };
    let content_type = header("content-type");
    let retry_after = header("retry-after");
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    Sent {
        reply: Reply {
            status,
            content_type,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        },
        retry_after,
    }
}

/// `GET /me` through the real router.
async fn me(h: &Harness, token: &str) -> Sent {
    send(app(h.state.clone()), "GET", "/me", Some(token)).await
}

/// A test-only router: the pending write routes and `/me`, each behind `AuthUser`.
fn writes(state: &AppState) -> Router {
    async fn ok(_: AuthUser) -> StatusCode {
        StatusCode::NO_CONTENT
    }
    Router::new()
        .route("/me", get(ok))
        .route("/orders", post(ok).get(ok))
        .route("/products/{id}/reviews/mine", put(ok).get(ok))
        .route("/reviews/{id}/report", post(ok))
        .with_state(state.clone())
}

/// Asserts a contract-valid 429 `rate_limited` with an integer `Retry-After`.
fn assert_limited(sent: &Sent, path: &str, method: &str, retry_after: u64) {
    assert_eq!(sent.reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(sent.reply.body["code"], "rate_limited");
    assert_eq!(sent.reply.body["status"], 429);
    assert_contract(path, method, &sent.reply);
    let doc = support::contract();
    let declared = support::resolve(&doc, &doc["paths"][path][method]["responses"]["429"]);
    assert_eq!(declared["headers"]["Retry-After"]["required"], true);
    let value: u64 = sent
        .retry_after
        .as_deref()
        .expect("Retry-After is required")
        .parse()
        .expect("Retry-After is an integer");
    assert_eq!(value, retry_after);
}

#[tokio::test]
async fn story_4_4_ac1_burst_of_30_is_allowed_and_the_31st_is_429() {
    let h = Harness::new(&[]);
    let a = token("uid-a");
    for i in 0..30 {
        let r = me(&h, &a).await;
        assert_eq!(r.reply.status, StatusCode::OK, "call {i}");
    }
    assert_eq!(h.provisions(), 30);
    let r = me(&h, &a).await;
    assert_limited(&r, "/me", "get", 1);
    assert_eq!(h.provisions(), 30, "a limited call does no database work");
}

#[tokio::test]
async fn story_4_4_ac2_refill_after_500_ms_and_other_users_are_unaffected() {
    let h = Harness::new(&[]);
    let a = token("uid-a");
    for _ in 0..30 {
        assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    }
    assert_limited(&me(&h, &a).await, "/me", "get", 1);
    let b = me(&h, &token("uid-b")).await;
    assert_eq!(b.reply.status, StatusCode::OK, "user B has its own bucket");
    h.advance(Duration::from_millis(500));
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    assert_limited(&me(&h, &a).await, "/me", "get", 1);
}

#[tokio::test]
async fn story_4_4_ac1_lowered_burst_flag_applies() {
    let h = Harness::new(&[("ratelimit.user_burst", 2)]);
    let a = token("uid-a");
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    assert_limited(&me(&h, &a).await, "/me", "get", 1);
}

#[tokio::test]
async fn story_4_4_ac1_lowered_limit_applies_when_the_snapshot_changes() {
    let mut h = Harness::new(&[]);
    let a = token("uid-a");
    for _ in 0..3 {
        assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    }
    let (low, _) = Flags::from_rows([("ratelimit.user_burst".to_string(), json!(1))]);
    h.state.flags = FlagsCache::new(low);
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    assert_limited(&me(&h, &a).await, "/me", "get", 1);
}

#[tokio::test]
async fn story_4_4_ac1_a_higher_limit_cannot_be_set() {
    let (flags, dropped) = Flags::from_rows([("ratelimit.user_burst".to_string(), json!(31))]);
    assert_eq!(dropped, 1, "flags validation refuses a raise");
    let mut h = Harness::new(&[]);
    h.state.flags = FlagsCache::new(flags);
    let a = token("uid-a");
    for _ in 0..30 {
        assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    }
    assert_limited(&me(&h, &a).await, "/me", "get", 1);
}

#[tokio::test]
async fn story_4_4_ac2_orders_bucket_is_10_and_leaves_general_tokens() {
    let h = Harness::new(&[]);
    let router = writes(&h.state);
    let a = token("uid-a");
    for i in 0..10 {
        let r = send(router.clone(), "POST", "/orders", Some(&a)).await;
        assert_eq!(r.reply.status, StatusCode::NO_CONTENT, "order {i}");
    }
    let r = send(router.clone(), "POST", "/orders", Some(&a)).await;
    assert_limited(&r, "/orders", "post", 6);
    let r = send(router.clone(), "GET", "/orders", Some(&a)).await;
    assert_eq!(
        r.reply.status,
        StatusCode::NO_CONTENT,
        "reads use only general"
    );
    let r = send(router, "GET", "/me", Some(&a)).await;
    assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn story_4_4_ac2_review_writes_share_a_bucket_of_10_with_retry_after_6() {
    let h = Harness::new(&[]);
    let router = writes(&h.state);
    let a = token("uid-a");
    let id = "00000000-0000-0000-0000-000000000001";
    let mine = format!("/products/{id}/reviews/mine");
    let report = format!("/reviews/{id}/report");
    for i in 0..10 {
        let (method, uri) = if i % 2 == 0 {
            ("PUT", mine.as_str())
        } else {
            ("POST", report.as_str())
        };
        let r = send(router.clone(), method, uri, Some(&a)).await;
        assert_eq!(r.reply.status, StatusCode::NO_CONTENT, "write {i}");
    }
    let r = send(router.clone(), "PUT", &mine, Some(&a)).await;
    assert_limited(&r, "/products/{id}/reviews/mine", "put", 6);
    let r = send(router.clone(), "POST", &report, Some(&a)).await;
    assert_limited(&r, "/reviews/{id}/report", "post", 6);
    let r = send(router.clone(), "GET", &mine, Some(&a)).await;
    assert_eq!(
        r.reply.status,
        StatusCode::NO_CONTENT,
        "reads use only general"
    );
    let r = send(router.clone(), "POST", "/orders", Some(&a)).await;
    assert_eq!(r.reply.status, StatusCode::NO_CONTENT, "orders has its own");
    h.advance(Duration::from_secs(6));
    let r = send(router, "PUT", &mine, Some(&a)).await;
    assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn story_4_4_ac1_public_routes_are_never_limited_by_the_api() {
    let h = Harness::new(&[("ratelimit.user_burst", 1)]);
    for _ in 0..5 {
        let r = send(app(h.state.clone()), "GET", "/products", None).await;
        assert_ne!(r.reply.status, StatusCode::TOO_MANY_REQUESTS);
    }
    for _ in 0..40 {
        let r = send(app(h.state.clone()), "GET", "/currencies", None).await;
        assert_eq!(r.reply.status, StatusCode::OK);
    }
    // A token on a public route is ignored: no extractor, no bucket.
    let a = token("uid-a");
    for _ in 0..5 {
        let r = send(app(h.state.clone()), "GET", "/currencies", Some(&a)).await;
        assert_eq!(r.reply.status, StatusCode::OK);
    }
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
}

#[tokio::test]
async fn story_4_4_ac1_bad_tokens_are_401_and_take_no_tokens() {
    let h = Harness::new(&[("ratelimit.user_burst", 1)]);
    let bad = keys().other.sign(&header(KID), &claims("uid-a"));
    for _ in 0..5 {
        assert_unauthenticated(&me(&h, &bad).await.reply);
    }
    assert_eq!(h.provisions(), 0);
    assert_eq!(me(&h, &token("uid-a")).await.reply.status, StatusCode::OK);
}
