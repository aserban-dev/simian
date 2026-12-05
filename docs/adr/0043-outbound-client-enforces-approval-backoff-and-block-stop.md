# 0043. Make the shared outbound client enforce register approval, host binding, timeouts, Retry-After, backoff and a stop-and-flag block state

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4 (round 2, review findings SEC-1, SEC-2, SEC-3; amended round 3 for SEC-8, SEC-9, SEC-10, SEC-12)
- **Rules touched:** S-1, S-3, S-4, S-5, S-8, C-5, C-8, C-12, FR-60.AC-5, FR-61.AC-3, FR-10.AC-10

## Context

ADR 0040 made `integrations::http::OutboundClient` the only outbound HTTP client, but left approval, backoff and block handling to convention. The stage-4 check is that S-1 to S-8 are enforced in code through the shared client, not by convention (`security-compliance.md`). Spine AD-16, AD-19.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Config lists the enabled systems per environment; reviewers check config against the register | No build step | Approval is convention; dev and staging are open; config can name any domain |
| B. The build reads `docs/source-register.md` and embeds each row's domain and Status; the client refuses anything not `Approved`, in every environment, and pins each call to its row's host | Approval is checked by code; one source of truth; a register change needs a commit and a build | A register edit takes effect only after a deploy; disabling is still instant through flags |
| C. A runtime egress proxy with an allowlist | Also catches calls outside the client | New infrastructure; the client still needs backoff and block logic |

## Decision

Option B. The client is the only reqwest constructor in the backend and in `simian-seed` (lint test). Its rules:

1. **Approval (S-1).** `backend/crates/integrations/build.rs` parses the register table into `(system, domain, status)` and embeds it. Each `System` enum variant names exactly one register row by its `System` cell. Before any network I/O the client refuses (`OutboundError::NotApproved`) a variant whose row is missing or whose Status does not start with `Approved`. This holds in `dev`, `staging` and `prod` alike. A test fails the build when a variant has no row; a variant whose row is not `Approved` compiles but can never call out.
2. **Host binding (S-1, C-5).** The client takes a `System` and a path or a full URL. Each variant pins its host in code, and a build test checks that the pinned host lies within its row's `Domain` (the register drops `www.`, so `www.googleapis.com` lies within `googleapis.com`). A URL must be `https` on exactly the pinned host, or the call is refused. Image-source and R2 variants allow any subdomain of their row's domain, because CDNs and bucket hosts vary. Redirects are off (`redirect::Policy::none()`); a 3xx is an error and is never followed. No proxy is used (`no_proxy()`), and the `User-Agent` is fixed: `simian/<version> (+<privacy-page URL>)`.
3. **Seed URLs (FR-60.AC-5).** Every `image_url` in the manual-override CSV is parsed at load time and must resolve to an `Approved` image-source system by host. Otherwise the seed fails before any network call, listing the offending lines.
4. **Timeouts (S-4, C-8).** `SystemPolicy` has required, finite `connect_timeout` and `request_timeout` fields (`Duration`, not `Option`); defaults 5 s and 15 s, image downloads 60 s. A test asserts every variant has a policy.
5. **Retry-After and backoff (S-4).** Retries apply to connection errors, 408, 429, 500, 502, 503 and 504, and only for idempotent requests or requests that carry an idempotency key. The wait is exponential with full jitter (base 500 ms, factor 2, cap 30 s, default 4 attempts). On 429 or 503 a `Retry-After` header (delta-seconds or HTTP-date) is always honoured: the wait is the larger of `Retry-After` and the backoff.
6. **Per-system hold (S-4, amended round 3 for SEC-8).** Every 429 or 503 response, on any request (idempotent or not, job, request path or seed), sets the system's hold: `system_holds(system PK, hold_until)` is upserted to `max(hold_until, now + max(Retry-After, current backoff))`, in the database and in the process at once. Before any I/O the client reads the hold (one primary-key query, not cached; outbound volume is low) and, while `now < hold_until`, refuses the call without network I/O with `OutboundError::Throttled { retry_at: hold_until }`. So no job, request-path call (geocoding, Apple code exchange, JWKS fetch) or seed fetch reaches the system before `Retry-After` expires, in any replica or process. Waits up to `max_inline_wait` (60 s) are done in line by the call that got the response; longer holds return `Throttled` at once. Callers handle `Throttled` as follows:
   - jobs: back to `pending` with `run_at = retry_at`, without spending an attempt;
   - request path: the feature degrades as when its switch is off (ADR 0040), for example an address saves without coordinates, and other cases return 503 `unavailable` with `Retry-After`; JWKS keeps using its cached keys while they are within their `Cache-Control` lifetime;
   - `simian-seed`: aborts with exit code 3 and names the system and `retry_at` (item 9).
7. **Rate limits (S-3, FR-61.AC-3).** Each variant has a `governor` limiter and a concurrency semaphore. Their values are the register row's `Limits`, embedded by the build, or lower values from flags (`systems.<system>.rate`); flags can lower a limit, never raise it.
8. **Block state: stop and flag (S-5, amended round 3 for SEC-8, SEC-9).** The client puts a system into `blocked` when:
   - it gets 451 from any call, or 403 from any call (no prior-success history is needed, so a source that refuses from its first call, including an image fetch, is blocked);
   - it gets 401 from a credential exchange;
   - it records a third **throttle event** for the system within 10 minutes. A throttle event is a 429 that outlasts all retries, or any hold longer than `max_inline_wait`. Events are rows in `system_throttle_events(system, at)` in the database, so the count spans every replica and `simian-seed` run. Rows older than 24 h are deleted by the job runner.

   `blocked` is a row in `system_blocks(system, since, reason_code, announced_at NULL)`, read on every call with the hold. A blocked system is refused without network I/O (`OutboundError::Blocked`) and its feature degrades as if its kill switch were off. Only the owner clears it, with `simian-seed systems unblock <system>`, after reviewing the cause. There is no automatic unblock, no fallback to another source to get around the block, and no change of IP, User-Agent or credentials.
9. **Flagging the owner (S-5, SEC-10).** Alerting is driven by the database, so a block or hold set by `simian-seed` outside Azure is flagged too. On every poll (30 s) the API's job runner logs `external_system_blocked {system, reason_code}` for each `system_blocks` row with `announced_at` NULL, then sets it, and logs `external_system_throttled {system, retry_at}` once for each hold longer than `max_inline_wait`. Log Analytics alert rules on both events mail the owner (ADR 0041). `simian-seed` also prints the same event to its own output.
10. **Seed runs.** A `Blocked`, `NotApproved` or `Throttled` error aborts `simian-seed` with exit code 3 and names the system (and `retry_at` for `Throttled`); nothing is skipped silently. The one exception is item 12.
11. **Jobs.** A job whose system is blocked or switched off is put back to `pending` with its `run_at` moved on by the backoff, without spending an attempt. Overdue alerts still fire (ADR 0032).
12. **Variants and hosts (amended round 3 for SEC-12).** Each variant names one register row. Besides the API variants in spine AD-16 there are:
    - `cdn_public`: the public R2 custom domain that the app reads images from. `simian-seed verify` uses it for FR-61.AC-4, and the app's `images` adapter is bound to the same row (ADR 0045).
    - `r2_upload`: the account's `r2.cloudflarestorage.com` host, seed only.
    - One per public image source: `pixabay`, `openverse`, `pexels` (only once OD-3 decides it), `burst` (manual banners only). Openverse search returns results hosted on other domains. The seed downloads a result only when its host lies within an `Approved` image-source row's domain; other results are skipped without any request and listed in the seed report (`skipped_unapproved_host`). This skip is the only one allowed, and it is reported, not silent.
    - Dev-only sources: `dummyjson`, `fakestoreapi`, `lorem_picsum`. They are compiled only with the `dev-sources` cargo feature, which the release and staging/prod builds never enable (a CI check fails if they do), so no record or image from them reaches a public build (FR-58.AC-7, FR-62.AC-2).

## Consequences

- Every `System` variant needs an `Approved` register row before it can be used anywhere. Today the register has no rows, so every integration is refused until the owner approves them. Veronel (Security & Compliance) drafts the rows; the variants and domains are listed in spine AD-16.
- A system with several hosts (Google) is several variants and several rows, one domain each.
- Integration tests run against a local fake server through a test-only `System::Fake` variant that exists only under `#[cfg(test)]`.

## Compliance

Implements S-1, S-3, S-4, S-5 and C-12 in code; S-8 is ADR 0040. The client logs only C-9 fields: `system`, `status`, `attempt`, `duration_ms`, `error_code`. URLs, bodies and headers are never logged.
