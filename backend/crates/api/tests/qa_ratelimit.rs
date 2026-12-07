//! Story 4-4 QA (FR-55, AD-14, ADR 0039): edges of the per-user token buckets that
//! `ratelimit.rs` leaves open: the sustained 120/min rate, each lowered `ratelimit.*`
//! flag, refused raises of the write limits, general tokens spent by writes, honouring
//! `Retry-After`, per-user write buckets and `PATCH /me`. In-memory key source and
//! account store, a dead pool and a fake monotonic clock (T-5): no database, no sleeps.
//! The pending `/orders` and review writes go through a test-only router (C-B7).

mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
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
use simian_domain::flags::Flags;
use support::auth::*;
use tower::ServiceExt;

const REVIEW: &str = "/products/00000000-0000-0000-0000-000000000001/reviews/mine";

struct Harness {
    state: AppState,
    clock: Arc<AtomicU64>,
}

impl Harness {
    fn new(flags: &[(&str, i64)]) -> Harness {
        let clock = Arc::new(AtomicU64::new(0));
        let nanos = clock.clone();
        let limiter = UserLimiter::new(MonoClock::new(move || {
            Duration::from_nanos(nanos.load(Ordering::SeqCst))
        }));
        let (flags, dropped) =
            Flags::from_rows(flags.iter().map(|(k, v)| (k.to_string(), json!(v))));
        assert_eq!(dropped, 0, "test flags must be valid");
        let mut state = state(
            dead_pool(),
            Auth {
                limiter: Arc::new(limiter),
                ..auth(source(), Arc::new(MemoryAccounts::default()))
            },
        );
        state.flags = FlagsCache::new(flags);
        Harness { state, clock }
    }

    fn advance(&self, by: Duration) {
        self.clock
            .fetch_add(u64::try_from(by.as_nanos()).unwrap(), Ordering::SeqCst);
    }

    /// The pending write routes and `/me`, each behind `AuthUser`.
    fn writes(&self) -> Router {
        async fn ok(_: AuthUser) -> StatusCode {
            StatusCode::NO_CONTENT
        }
        Router::new()
            .route("/me", get(ok))
            .route("/orders", post(ok))
            .route("/products/{id}/reviews/mine", put(ok))
            .with_state(self.state.clone())
    }
}

struct Sent {
    reply: Reply,
    retry_after: Option<String>,
}

async fn send(router: Router, method: &str, uri: &str, token: &str, body: Option<Value>) -> Sent {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", format!("Bearer {token}"));
    let body = match body {
        Some(v) => {
            req = req.header("content-type", "application/json");
            Body::from(v.to_string())
        }
        None => Body::empty(),
    };
    let response = router.oneshot(req.body(body).unwrap()).await.unwrap();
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

async fn me(h: &Harness, token: &str) -> Sent {
    send(app(h.state.clone()), "GET", "/me", token, None).await
}

/// A 429 `rate_limited`, valid against the contract, with `Retry-After` = `secs`.
fn assert_limited(sent: &Sent, path: &str, method: &str, secs: u64) {
    assert_eq!(sent.reply.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(sent.reply.body["code"], "rate_limited");
    assert_contract(path, method, &sent.reply);
    let value: u64 = sent
        .retry_after
        .as_deref()
        .expect("Retry-After is required")
        .parse()
        .expect("Retry-After is an integer");
    assert_eq!(value, secs, "Retry-After");
}

#[tokio::test]
async fn story_4_4_ac1_sustained_rate_is_exactly_120_per_minute() {
    let h = Harness::new(&[]);
    let a = token("uid-a");
    for _ in 0..30 {
        assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    }
    // One token every 500 ms: over the next minute, one call per step passes and a
    // second call in the same step is refused, so 120 calls a minute and no more.
    let mut allowed = 0;
    for step in 0..120 {
        h.advance(Duration::from_millis(500));
        assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK, "step {step}");
        allowed += 1;
        assert_limited(&me(&h, &a).await, "/me", "get", 1);
    }
    assert_eq!(allowed, 120);
}

#[tokio::test]
async fn story_4_4_ac1_lowered_user_per_minute_slows_the_refill() {
    let h = Harness::new(&[
        ("ratelimit.user_per_minute", 6),
        ("ratelimit.user_burst", 1),
    ]);
    let a = token("uid-a");
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    assert_limited(&me(&h, &a).await, "/me", "get", 10);
    h.advance(Duration::from_secs(9));
    assert_limited(&me(&h, &a).await, "/me", "get", 1);
    h.advance(Duration::from_secs(1));
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
}

#[tokio::test]
async fn story_4_4_ac1_lowered_orders_per_minute_applies() {
    let h = Harness::new(&[("ratelimit.orders_per_minute", 2)]);
    let a = token("uid-a");
    for _ in 0..2 {
        let r = send(h.writes(), "POST", "/orders", &a, None).await;
        assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
    }
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_limited(&r, "/orders", "post", 30);
}

#[tokio::test]
async fn story_4_4_ac1_lowered_reviews_per_minute_applies() {
    let h = Harness::new(&[("ratelimit.reviews_per_minute", 1)]);
    let a = token("uid-a");
    let r = send(h.writes(), "PUT", REVIEW, &a, None).await;
    assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
    let r = send(h.writes(), "PUT", REVIEW, &a, None).await;
    assert_limited(&r, "/products/{id}/reviews/mine", "put", 60);
}

#[tokio::test]
async fn story_4_4_ac1_raised_limits_are_refused_and_defaults_hold() {
    let (flags, dropped) = Flags::from_rows([
        ("ratelimit.user_per_minute".to_string(), json!(121)),
        ("ratelimit.orders_per_minute".to_string(), json!(11)),
        ("ratelimit.reviews_per_minute".to_string(), json!(1000)),
    ]);
    assert_eq!(dropped, 3, "config can only lower the limits");
    let mut h = Harness::new(&[]);
    h.state.flags = FlagsCache::new(flags);
    let a = token("uid-a");
    for _ in 0..10 {
        let r = send(h.writes(), "POST", "/orders", &a, None).await;
        assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
    }
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_limited(&r, "/orders", "post", 6);
    for _ in 0..10 {
        let r = send(h.writes(), "PUT", REVIEW, &a, None).await;
        assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
    }
    let r = send(h.writes(), "PUT", REVIEW, &a, None).await;
    assert_limited(&r, "/products/{id}/reviews/mine", "put", 6);
}

#[tokio::test]
async fn story_4_4_ac1_write_calls_also_spend_general_tokens() {
    let h = Harness::new(&[("ratelimit.user_burst", 3)]);
    let a = token("uid-a");
    for _ in 0..3 {
        let r = send(h.writes(), "POST", "/orders", &a, None).await;
        assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
    }
    // The orders bucket still has 7 tokens; the general bucket is empty.
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_limited(&r, "/orders", "post", 1);
    assert_limited(&me(&h, &a).await, "/me", "get", 1);
}

#[tokio::test]
async fn story_4_4_ac2_waiting_retry_after_is_enough() {
    let h = Harness::new(&[]);
    let a = token("uid-a");
    for _ in 0..10 {
        let r = send(h.writes(), "POST", "/orders", &a, None).await;
        assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
    }
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_limited(&r, "/orders", "post", 6);
    h.advance(Duration::from_secs(5));
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_limited(&r, "/orders", "post", 1);
    h.advance(Duration::from_secs(1));
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn story_4_4_ac2_write_buckets_are_per_user() {
    let h = Harness::new(&[("ratelimit.orders_per_minute", 1)]);
    let a = token("uid-a");
    let b = token("uid-b");
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_eq!(r.reply.status, StatusCode::NO_CONTENT);
    let r = send(h.writes(), "POST", "/orders", &a, None).await;
    assert_limited(&r, "/orders", "post", 60);
    let r = send(h.writes(), "POST", "/orders", &b, None).await;
    assert_eq!(r.reply.status, StatusCode::NO_CONTENT, "user B has its own");
}

#[tokio::test]
async fn story_4_4_ac2_patch_me_is_limited_with_a_contract_valid_429() {
    let h = Harness::new(&[("ratelimit.user_burst", 1)]);
    let a = token("uid-a");
    assert_eq!(me(&h, &a).await.reply.status, StatusCode::OK);
    let r = send(
        app(h.state.clone()),
        "PATCH",
        "/me",
        &a,
        Some(json!({"language": "es"})),
    )
    .await;
    assert_limited(&r, "/me", "patch", 1);
}
