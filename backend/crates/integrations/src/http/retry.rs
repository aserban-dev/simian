//! Retry rules (S-4, ADR 0043 item 5): which responses and methods are retried, the
//! full-jitter exponential backoff, and `Retry-After` parsing.

use std::time::{Duration, SystemTime};

use reqwest::Method;

/// Attempts per call, the first included.
pub const MAX_ATTEMPTS: u32 = 4;
/// Backoff base (the first retry's ceiling).
pub const BASE: Duration = Duration::from_millis(500);
/// Backoff ceiling.
pub const CAP: Duration = Duration::from_secs(30);
/// Longest `Retry-After` waited in line; longer ones return `Throttled`.
pub const MAX_INLINE_WAIT: Duration = Duration::from_secs(60);

/// The wait before retry `retry` (1-based): `jitter * min(CAP, BASE * 2^(retry-1))`,
/// with `jitter` clamped to `[0, 1]`.
pub fn backoff(retry: u32, jitter: f64) -> Duration {
    let exp = retry.saturating_sub(1).min(16);
    let ceiling = BASE.saturating_mul(1 << exp).min(CAP);
    let jitter = if jitter.is_nan() {
        0.0
    } else {
        jitter.clamp(0.0, 1.0)
    };
    ceiling.mul_f64(jitter)
}

/// Statuses worth another attempt: 408, 429, 500, 502, 503, 504.
pub fn retryable(status: u16) -> bool {
    matches!(status, 408 | 429 | 500 | 502 | 503 | 504)
}

/// Methods that are idempotent by definition: GET, HEAD, PUT, DELETE, OPTIONS.
pub fn idempotent(method: &Method) -> bool {
    [
        Method::GET,
        Method::HEAD,
        Method::PUT,
        Method::DELETE,
        Method::OPTIONS,
    ]
    .contains(method)
}

/// A `Retry-After` value (delta-seconds or HTTP-date) as a wait from `now`. A date in
/// the past is no wait; an unparseable value is `None`.
pub fn parse_retry_after(value: &str, now: SystemTime) -> Option<Duration> {
    let value = value.trim();
    if let Ok(secs) = value.parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    let at = httpdate::parse_http_date(value).ok()?;
    Some(at.duration_since(now).unwrap_or(Duration::ZERO))
}
