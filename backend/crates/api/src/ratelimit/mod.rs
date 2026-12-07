//! Per-user token buckets (story 4-4, FR-55, AD-14, ADR 0039). The `AuthUser` extractor
//! checks them right after the ID token is verified, keyed by the verified Firebase uid,
//! before any database work. Public routes are never limited here (edge only).
//! Buckets live in this process, so each API replica counts on its own (the architecture
//! spine accepts this per-replica approximation).
//!
//! Every authenticated call takes one token from the general bucket
//! (`ratelimit.user_per_minute`, burst `ratelimit.user_burst`); `POST /orders` and the
//! review writes also take one from their write bucket (per-minute value, burst = that
//! value). Quotas come from the live flags snapshot through [`Flags::limit`], which caps
//! them at the AD-14 defaults; when they change, the buckets are rebuilt.

use std::num::NonZeroU32;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use governor::clock::Clock;
use governor::middleware::NoOpMiddleware;
use governor::state::keyed::HashMapStateStore;
use governor::{Quota, RateLimiter};
use simian_domain::flags::Flags;
use tracing::warn;

use crate::problem;

/// How often buckets that are back to full are dropped.
pub const PRUNE_INTERVAL: Duration = Duration::from_secs(60);

/// A token bucket family; its name is the `reason_code` of the `rate_limited` log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bucket {
    /// Every authenticated call.
    General,
    /// `POST /orders`.
    Orders,
    /// `PUT /products/{id}/reviews/mine` and `POST /reviews/{id}/report`.
    Reviews,
}

impl Bucket {
    pub fn name(self) -> &'static str {
        match self {
            Bucket::General => "general",
            Bucket::Orders => "orders",
            Bucket::Reviews => "reviews",
        }
    }
}

/// The bucket a call draws from besides the general one; `General` when none.
/// `route` is the `MatchedPath` template.
pub fn classify(method: &Method, route: Option<&str>) -> Bucket {
    match (method.as_str(), route) {
        ("POST", Some("/orders")) => Bucket::Orders,
        ("PUT", Some("/products/{id}/reviews/mine")) | ("POST", Some("/reviews/{id}/report")) => {
            Bucket::Reviews
        }
        _ => Bucket::General,
    }
}

/// A refused call: 429 `rate_limited` with `Retry-After` in whole seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limited {
    pub retry_after_secs: u64,
    pub bucket: Bucket,
}

impl IntoResponse for Limited {
    fn into_response(self) -> Response {
        let mut response = problem(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limited",
            "Too Many Requests",
        );
        // The contract's header is an int32.
        let secs = self.retry_after_secs.min(i32::MAX as u64);
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(secs));
        response
    }
}

/// Whole seconds to wait, rounded up, at least 1.
pub fn retry_after_secs(wait: Duration) -> u64 {
    (wait.as_secs() + u64::from(wait.subsec_nanos() > 0)).max(1)
}

/// A monotonic time source: time elapsed since a fixed origin (T-5).
#[derive(Clone)]
pub struct MonoClock(Arc<dyn Fn() -> Duration + Send + Sync>);

impl MonoClock {
    pub fn new(now: impl Fn() -> Duration + Send + Sync + 'static) -> MonoClock {
        MonoClock(Arc::new(now))
    }

    /// The process's monotonic clock.
    pub fn system() -> MonoClock {
        let origin = Instant::now();
        MonoClock::new(move || origin.elapsed())
    }
}

impl Clock for MonoClock {
    type Instant = Duration;

    fn now(&self) -> Duration {
        (self.0)()
    }
}

/// The effective limits, read from the flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quotas {
    pub user_per_minute: NonZeroU32,
    pub user_burst: NonZeroU32,
    pub orders_per_minute: NonZeroU32,
    pub reviews_per_minute: NonZeroU32,
}

impl Quotas {
    pub fn from_flags(flags: &Flags) -> Quotas {
        let get = |key: &str| {
            let value = flags.limit(key).unwrap_or(1).clamp(1, i64::from(u32::MAX));
            NonZeroU32::new(u32::try_from(value).unwrap_or(1)).unwrap_or(NonZeroU32::MIN)
        };
        Quotas {
            user_per_minute: get("ratelimit.user_per_minute"),
            user_burst: get("ratelimit.user_burst"),
            orders_per_minute: get("ratelimit.orders_per_minute"),
            reviews_per_minute: get("ratelimit.reviews_per_minute"),
        }
    }
}

type Keyed = RateLimiter<String, HashMapStateStore<String>, MonoClock, NoOpMiddleware<Duration>>;

struct Buckets {
    quotas: Quotas,
    general: Keyed,
    orders: Keyed,
    reviews: Keyed,
}

impl Buckets {
    fn new(quotas: Quotas, clock: &MonoClock) -> Buckets {
        let keyed = |quota: Quota| Keyed::hashmap_with_clock(quota, clock.clone());
        Buckets {
            quotas,
            general: keyed(
                Quota::per_minute(quotas.user_per_minute).allow_burst(quotas.user_burst),
            ),
            orders: keyed(Quota::per_minute(quotas.orders_per_minute)),
            reviews: keyed(Quota::per_minute(quotas.reviews_per_minute)),
        }
    }

    fn get(&self, bucket: Bucket) -> &Keyed {
        match bucket {
            Bucket::General => &self.general,
            Bucket::Orders => &self.orders,
            Bucket::Reviews => &self.reviews,
        }
    }
}

/// The keyed buckets of every signed-in user on this replica.
pub struct UserLimiter {
    clock: MonoClock,
    buckets: RwLock<Option<Arc<Buckets>>>,
}

impl Default for UserLimiter {
    fn default() -> Self {
        UserLimiter::new(MonoClock::system())
    }
}

impl UserLimiter {
    pub fn new(clock: MonoClock) -> UserLimiter {
        UserLimiter {
            clock,
            buckets: RwLock::new(None),
        }
    }

    /// The buckets for `quotas`, rebuilt (state dropped) when the quotas changed.
    fn buckets(&self, quotas: Quotas) -> Arc<Buckets> {
        let current = match self.buckets.read() {
            Ok(b) => b.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        if let Some(b) = current.filter(|b| b.quotas == quotas) {
            return b;
        }
        let mut slot = match self.buckets.write() {
            Ok(b) => b,
            Err(poisoned) => poisoned.into_inner(),
        };
        match slot.as_ref() {
            Some(b) if b.quotas == quotas => b.clone(),
            _ => {
                let built = Arc::new(Buckets::new(quotas, &self.clock));
                *slot = Some(built.clone());
                built
            }
        }
    }

    /// Takes one token for `uid` from the general bucket, then from the call's write
    /// bucket. Logs `rate_limited` (bucket name only) on refusal.
    pub fn check(
        &self,
        flags: &Flags,
        uid: &str,
        method: &Method,
        route: Option<&str>,
    ) -> Result<(), Limited> {
        let buckets = self.buckets(Quotas::from_flags(flags));
        let key = uid.to_owned();
        let write = classify(method, route);
        let order: &[Bucket] = match write {
            Bucket::General => &[Bucket::General],
            other => &[Bucket::General, other],
        };
        for &bucket in order {
            if let Err(not_until) = buckets.get(bucket).check_key(&key) {
                let wait = not_until.wait_time_from(self.clock.now());
                warn!(event = "rate_limited", reason_code = bucket.name());
                return Err(Limited {
                    retry_after_secs: retry_after_secs(wait),
                    bucket,
                });
            }
        }
        Ok(())
    }

    /// Drops the buckets that are back to full (governor keeps a key one emission
    /// interval longer), so memory stays bounded.
    pub fn prune(&self) {
        let current = match self.buckets.read() {
            Ok(b) => b.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        if let Some(b) = current {
            for keyed in [&b.general, &b.orders, &b.reviews] {
                keyed.retain_recent();
                keyed.shrink_to_fit();
            }
        }
    }

    /// How many buckets are held, summed over the three families (a user who also
    /// wrote counts once per family).
    pub fn len(&self) -> usize {
        let current = match self.buckets.read() {
            Ok(b) => b.clone(),
            Err(poisoned) => poisoned.into_inner().clone(),
        };
        current.map_or(0, |b| b.general.len() + b.orders.len() + b.reviews.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Calls [`UserLimiter::prune`] every [`PRUNE_INTERVAL`] for the life of the process.
pub fn spawn_pruner(limiter: Arc<UserLimiter>) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(PRUNE_INTERVAL);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        tick.tick().await; // The first tick is immediate; nothing to prune yet.
        loop {
            tick.tick().await;
            limiter.prune();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn fake() -> (Arc<AtomicU64>, UserLimiter) {
        let nanos = Arc::new(AtomicU64::new(0));
        let n = nanos.clone();
        let clock = MonoClock::new(move || Duration::from_nanos(n.load(Ordering::SeqCst)));
        (nanos, UserLimiter::new(clock))
    }

    fn advance(nanos: &AtomicU64, by: Duration) {
        nanos.fetch_add(u64::try_from(by.as_nanos()).unwrap(), Ordering::SeqCst);
    }

    fn flags(rows: &[(&str, i64)]) -> Flags {
        let (flags, dropped) =
            Flags::from_rows(rows.iter().map(|(k, v)| (k.to_string(), json!(v))));
        assert_eq!(dropped, 0);
        flags
    }

    const GET: Method = Method::GET;

    #[test]
    fn story_4_4_ac1_classify_uses_method_and_route_template() {
        assert_eq!(classify(&Method::POST, Some("/orders")), Bucket::Orders);
        assert_eq!(classify(&Method::GET, Some("/orders")), Bucket::General);
        assert_eq!(
            classify(&Method::PUT, Some("/products/{id}/reviews/mine")),
            Bucket::Reviews
        );
        assert_eq!(
            classify(&Method::GET, Some("/products/{id}/reviews/mine")),
            Bucket::General
        );
        assert_eq!(
            classify(&Method::POST, Some("/reviews/{id}/report")),
            Bucket::Reviews
        );
        assert_eq!(classify(&Method::POST, Some("/orders/x")), Bucket::General);
        assert_eq!(classify(&Method::PATCH, Some("/me")), Bucket::General);
        assert_eq!(classify(&Method::POST, None), Bucket::General);
    }

    #[test]
    fn story_4_4_ac1_quotas_default_to_ad14_and_only_lower() {
        let q = Quotas::from_flags(&Flags::default());
        assert_eq!(q.user_per_minute.get(), 120);
        assert_eq!(q.user_burst.get(), 30);
        assert_eq!(q.orders_per_minute.get(), 10);
        assert_eq!(q.reviews_per_minute.get(), 10);
        let q = Quotas::from_flags(&flags(&[("ratelimit.user_burst", 2)]));
        assert_eq!(q.user_burst.get(), 2);
        // Above the default: dropped by validation, so the default stays.
        let (high, dropped) = Flags::from_rows([("ratelimit.user_burst".to_string(), json!(99))]);
        assert_eq!(dropped, 1);
        assert_eq!(Quotas::from_flags(&high).user_burst.get(), 30);
    }

    #[test]
    fn story_4_4_ac2_retry_after_rounds_up_to_at_least_one() {
        assert_eq!(retry_after_secs(Duration::ZERO), 1);
        assert_eq!(retry_after_secs(Duration::from_millis(1)), 1);
        assert_eq!(retry_after_secs(Duration::from_millis(500)), 1);
        assert_eq!(retry_after_secs(Duration::from_secs(1)), 1);
        assert_eq!(retry_after_secs(Duration::from_millis(1001)), 2);
        assert_eq!(retry_after_secs(Duration::from_secs(6)), 6);
    }

    #[test]
    fn story_4_4_ac1_burst_then_refill() {
        let (clock, limiter) = fake();
        let f = Flags::default();
        for _ in 0..30 {
            assert_eq!(limiter.check(&f, "a", &GET, Some("/me")), Ok(()));
        }
        assert_eq!(
            limiter.check(&f, "a", &GET, Some("/me")),
            Err(Limited {
                retry_after_secs: 1,
                bucket: Bucket::General
            })
        );
        assert_eq!(limiter.check(&f, "b", &GET, Some("/me")), Ok(()));
        advance(&clock, Duration::from_millis(500));
        assert_eq!(limiter.check(&f, "a", &GET, Some("/me")), Ok(()));
        assert!(limiter.check(&f, "a", &GET, Some("/me")).is_err());
    }

    #[test]
    fn story_4_4_ac2_write_buckets_wait_six_seconds() {
        let (_, limiter) = fake();
        let f = Flags::default();
        for route in ["/products/{id}/reviews/mine", "/orders"] {
            let method = if route == "/orders" {
                Method::POST
            } else {
                Method::PUT
            };
            let uid = route;
            for _ in 0..10 {
                assert_eq!(limiter.check(&f, uid, &method, Some(route)), Ok(()));
            }
            let err = limiter.check(&f, uid, &method, Some(route)).unwrap_err();
            assert_eq!(err.retry_after_secs, 6);
            assert_eq!(err.bucket, classify(&method, Some(route)));
            // The general bucket still has tokens.
            assert_eq!(limiter.check(&f, uid, &GET, Some("/me")), Ok(()));
        }
    }

    #[test]
    fn story_4_4_ac1_lower_limit_rebuilds_the_buckets() {
        let (_, limiter) = fake();
        let f = Flags::default();
        for _ in 0..5 {
            assert_eq!(limiter.check(&f, "a", &GET, Some("/me")), Ok(()));
        }
        let low = flags(&[("ratelimit.user_burst", 2)]);
        assert_eq!(limiter.check(&low, "a", &GET, Some("/me")), Ok(()));
        assert_eq!(limiter.check(&low, "a", &GET, Some("/me")), Ok(()));
        assert!(limiter.check(&low, "a", &GET, Some("/me")).is_err());
    }

    #[test]
    fn story_4_4_ac1_prune_drops_full_buckets_only() {
        let (clock, limiter) = fake();
        let f = Flags::default();
        assert!(limiter.is_empty());
        limiter.check(&f, "a", &GET, Some("/me")).unwrap();
        limiter
            .check(&f, "b", &Method::POST, Some("/orders"))
            .unwrap();
        assert_eq!(limiter.len(), 3);
        limiter.prune();
        assert_eq!(limiter.len(), 3, "buckets not yet full are kept");
        // governor drops a key one emission interval after it is full (6 s for orders).
        advance(&clock, Duration::from_secs(11));
        limiter.prune();
        assert_eq!(
            limiter.len(),
            1,
            "the orders bucket is kept a little longer"
        );
        advance(&clock, Duration::from_secs(2));
        limiter.prune();
        assert!(limiter.is_empty());
    }

    #[test]
    fn story_4_4_ac2_limited_is_a_429_problem_with_retry_after() {
        let r = Limited {
            retry_after_secs: 6,
            bucket: Bucket::Reviews,
        }
        .into_response();
        assert_eq!(r.status(), StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(r.headers()[header::RETRY_AFTER], "6");
        assert_eq!(
            r.headers()[header::CONTENT_TYPE],
            "application/problem+json"
        );
    }
}
