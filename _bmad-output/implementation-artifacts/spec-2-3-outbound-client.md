---
title: 'OutboundClient enforcing register approval, switch, pinned host, timeouts and backoff'
type: 'feature'
created: '2026-12-06'
status: 'in-review'
baseline_revision: '1a39e43a553988759e1a403875b4953530c83efc'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/docs/adr/0043-outbound-client-enforces-approval-backoff-and-block-stop.md'
  - '{project-root}/backend/CLAUDE.md'
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** The backend has no outbound HTTP client, so nothing yet guarantees that a call to an external system is approved in `docs/source-register.md`, switched on, aimed at its pinned host, bounded in time and backed off (S-1, S-4, S-8, C-12, AD-16).

**Approach:** Add `simian_integrations::http::OutboundClient` (reqwest, the only HTTP client constructor) whose `send` checks approval (register embedded by `build.rs`), the kill switch and the URL before any I/O, then sends with per-variant timeouts and retries idempotent requests with full-jitter backoff honouring `Retry-After`.

## Boundaries & Constraints

**Always:** checks run before any network I/O and in every environment; a missing/non-`Approved` row is refused; URL must be `https`, no userinfo, default port, host exactly the pinned host (subdomains of the row domain only for image sources and `r2_upload`) and within the row's `Domain`; `redirect::Policy::none()`, `no_proxy()`, fixed `User-Agent`; every variant has finite `connect_timeout`/`request_timeout` (`Duration`); retries only on connection errors/timeouts, 408, 429, 500, 502, 503, 504 and only for idempotent methods (GET, HEAD, PUT, DELETE, OPTIONS) or requests marked idempotent; wait = `max(Retry-After, jitter * min(30 s, 500 ms * 2^(n-1)))`, 4 attempts total; logs only C-9 fields (`event`, `system`, `attempt`, `status`, `error_code`, `retry_at`); jitter, clock and transport injectable for deterministic tests (T-5).

**Never:** holds, blocks, throttle events or DB reads (story 2-4); rate/concurrency limiters (not in this story's ACs); wiring into `api`/`seed` callers; editing `docs/source-register.md`; following a 3xx; waiting in line for a `Retry-After` longer than 60 s.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Approved, on, good URL, 200 | GET pinned host | `Ok(Response)` after 1 attempt | none |
| Row missing / `Proposed` | any | no transport call | `Err(NotApproved)` |
| Switch off | approved row | no transport call | `Err(SwitchedOff)` |
| `http://`, other host, subdomain of exact-pin variant, port, userinfo | URL | no transport call | `Err(HostNotAllowed)` |
| Subdomain for image source / `r2_upload` | `https://cdn.pixabay.com/...` | allowed | none |
| 503 then 200, GET | | 2 attempts, wait = backoff | none |
| 503 x4, GET | | 4 attempts, last response returned | `Ok(503)` |
| 500, POST not marked idempotent | | 1 attempt | `Ok(500)` |
| 429 with `Retry-After: 10` (or HTTP-date) | jitter 0 | waits 10 s, retries | none |
| 429 with `Retry-After` > 60 s | | no further attempt | `Err(Throttled{retry_at})` |
| 3xx | | not followed | `Err(Redirect)` |
| connect error / timeout every attempt, GET | | 4 attempts | `Err(Connect)` / `Err(Timeout)` |

</intent-contract>

## Code Map

- `backend/crates/domain/src/systems.rs` -- `System` enum, `ALL`, `name()`; add dev-only `Dummyjson`, `Fakestoreapi`, `LoremPicsum` under domain feature `dev-sources`; `ALL` becomes `&'static [System]`.
- `backend/crates/domain/src/flags/mod.rs:61,76,211` -- iterate `System::ALL` (slice works unchanged); `Flags::switch(key)` gives the kill switch.
- `backend/crates/domain/src/flags/mod.rs:142` -- `approved_systems` register parser; mirror its cell rules (strip `*`/backticks, `## External systems` section, columns by header) for `(system, domain, status)` rows.
- `backend/crates/api/build.rs` -- pattern for copying the register to `OUT_DIR` (empty if absent, fail-closed).
- `backend/crates/api/src/telemetry.rs:20` -- C-9 `ALLOWED_FIELDS`.
- `backend/crates/api/src/jobs/mod.rs:33` -- `random_jitter()` pattern (std hasher keys, no `rand` dep).
- `docs/source-register.md` -- currently has no rows: every variant is refused today (fail-closed). Read-only.

## Tasks & Acceptance

**Execution:**
- `backend/Cargo.toml`, `backend/crates/integrations/Cargo.toml`, `backend/crates/domain/Cargo.toml` -- add `reqwest` 0.13 (no default features, `rustls-no-provider`), `rustls` (ring), `webpki-roots`, `url`, `httpdate`, `thiserror`, `tracing`, `tokio`; feature `dev-sources = ["simian-domain/dev-sources"]` -- AC-5, TLS without aws-lc/cmake.
- `backend/crates/integrations/build.rs` -- copy register to `OUT_DIR/source-register.md`, `rerun-if-changed` -- AC-1.
- `backend/crates/integrations/src/http/register.rs` -- parse `(system, domain, status)` rows; `approved(row)` = status starts with `approved` -- AC-1.
- `backend/crates/integrations/src/http/policy.rs` -- per-variant `SystemPolicy { host, subdomains, connect_timeout, request_timeout }` (exhaustive match) and `check_url` -- AC-2, AC-3.
- `backend/crates/integrations/src/http/retry.rs` -- `backoff(retry, jitter)`, `retryable(status)`, `idempotent(method)`, `parse_retry_after(value, now)` -- AC-3.
- `backend/crates/integrations/src/http/mod.rs` -- `OutboundClient`, `OutboundRequest`, `Response`, `OutboundError` (`code()`), `Transport` trait + reqwest transport, `Switches` trait (impl for `Flags`), `USER_AGENT`; logging -- AC-1..AC-4.
- `backend/crates/integrations/src/http/tests.rs` -- unit tests per matrix row with a fake transport, paused tokio time, fixed jitter; log-field capture; build test (each embedded row's domain contains the pinned host); lint test scanning `backend/crates/**/*.rs` and manifests for HTTP client constructors outside `integrations/src/http/` -- AC-1..AC-5.

**Acceptance Criteria:**
- Given the embedded register, when `OutboundClient::new` is used, then a variant without an `Approved` row is refused in every environment and the test register can only be injected from `#[cfg(test)]` code.
- Given a build without `dev-sources`, when compiling, then `System::Dummyjson` etc. do not exist; with `--features dev-sources` they do and have policies and switch keys.
- Given any source file outside `crates/integrations/src/http/` that names `reqwest::`, `hyper::client`, `hyper_util::client`, `ureq` or `isahc`, when the lint test runs, then it fails.

## Design Notes

`OutboundClient<T: Transport = ReqwestTransport>`; `ReqwestTransport` holds one `reqwest::Client` per variant (connect timeout is per client) built with the fixed rules. `send(&self, req) -> Result<Response, OutboundError>` order: register → switch → URL → loop {transport; classify; wait}. `User-Agent` is `simian/<CARGO_PKG_VERSION>`; the privacy-page URL is added when story 12-2 publishes the real host. `cdn_public` has no host known in code: its pin is its register row's `Domain`, exact.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean
- `cd backend && cargo clippy -p simian-integrations --all-targets --features dev-sources -- -D warnings` -- expected: clean
- `cd backend && cargo test -p simian-integrations -p simian-domain && cargo test -p simian-integrations --features dev-sources` -- expected: pass
- `cd backend && SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` (no DB: only DB tests fail) -- expected: non-DB tests pass

## Spec Change Log

## Review Triage Log

## Auto Run Result

Status: in-review
Blocking condition: none. Implemented and verified (fmt, clippy with and without `dev-sources`, `cargo test -p simian-integrations -p simian-domain` with and without `dev-sources`, workspace non-DB tests). Step-04 adversarial review was not run in this round: the run's USD budget was nearly spent; Filofteia (Code Reviewer) and Veronel (Security & Compliance) review at stage 7.
Notes: register has no rows yet, so every variant is refused (fail-closed) and the pinned-host test checks nothing until rows exist; hosts for openverse, burst, r2_upload and dev sources are unsourced choices; rustls ring provider is deprecated upstream (`#[allow(deprecated)]`); also edited outside `touches`: workspace and crate manifests, `Cargo.lock`, `crates/domain/src/systems.rs` (dev-sources variants, `ALL` as slice) and two tests that used the array type.
