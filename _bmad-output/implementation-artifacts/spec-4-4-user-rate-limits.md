---
title: 'In-process token buckets per user with 429 rate_limited'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '28f6c10d80c16a76dc85bcc878b70e0053cc45be'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/docs/adr/0039-rate-limits-in-process-and-cloudflare-edge.md'
warnings: []
deferred:
  - summary: >-
      No test checks that the running binary starts the bucket pruner (spawn_pruner is called only from main.rs).
    evidence: |-
      Only the unit test story_4_4_ac1_prune_drops_full_buckets_only calls prune() directly; deleting the spawn_pruner line keeps every test green. Same untested wiring as spawn_reloader. Fix: start background tasks from a helper and test it with paused tokio time.
    location: >-
      backend/crates/api/src/main.rs (spawn_pruner)
    severity: low
---

<intent-contract>

## Intent

**Problem:** Authenticated API calls are not limited, so one account can overload the API (epics.md Story 4.4, FR-55, AD-14, ADR 0039). The limit values already exist as `ratelimit.*` flags (`domain::flags::LIMITS`, clamped by `Flags::limit`) but nothing enforces them.

**Approach:** A `ratelimit` module in `crates/api/src/ratelimit/` holds keyed `governor` token buckets (general, orders, reviews) and is checked by the `AuthUser` extractor right after the ID token is verified, keyed by the verified Firebase uid (the user's identity, 1:1 with `users.firebase_uid`), before any database work. A denied call is 429 `rate_limited` with an integer `Retry-After`.

## Boundaries & Constraints

**Always:**
- General bucket on every authenticated call: `ratelimit.user_per_minute` (default 120) with burst `ratelimit.user_burst` (default 30). Write buckets, checked in addition: `POST /orders` → `ratelimit.orders_per_minute` (10/min, burst = the per-minute value); review writes `PUT /products/{id}/reviews/mine` and `POST /reviews/{id}/report` → `ratelimit.reviews_per_minute` (10/min, burst = the per-minute value). Classification uses method + `MatchedPath` template.
- Values come only from the live `FlagsCache` snapshot via `Flags::limit`, which already caps them at the AD-14 defaults, so config can only lower them. When the values change, the buckets are rebuilt with the new quotas.
- 429 body is the AD-12 problem `{type, title, status: 429, code: "rate_limited"}` (validated against the contract `RateLimited` response) with header `Retry-After` = whole seconds to wait, rounded up, at least 1.
- Time is injected (T-5): the limiter takes a monotonic clock; tests advance a fake clock, never sleep.
- Memory stays bounded: a background task every 60 s drops buckets that are back to full (`retain_recent`).
- Logs: one `rate_limited` event with only allowlisted fields (`event`, `reason_code` = bucket name); never the uid or token (C-9).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean; `governor` pinned in the workspace with `default-features = false, features = ["std"]`.

**Never:**
- No limit on public routes (edge only, ADR 0039); no per-IP limits in the API; no change to the contract, flags catalogue or `/config`.
- No stub handlers for the pending `/orders` or review routes (C-B7); their classification is tested through a test-only router using `AuthUser`.
- No edits to bookkeeping files (`CLAUDE.md`, `*/CLAUDE.md`, `AGENTS.md`, registers, ADR index, sprint-status).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Within burst | 30 `GET /me` for one user at one instant | all 200 | none |
| Over burst | 31st call at the same instant | 429 `rate_limited`, `Retry-After: 1` | no DB call for that request |
| Refill | after 31st, clock +500 ms | next call 200 | none |
| Other user | user B after user A is limited | 200 | none |
| Lowered limit | flag `ratelimit.user_burst` = 2 | 3rd immediate call 429 | none |
| Orders | 11 `POST /orders` at one instant | 11th 429; `GET /me` same user still allowed (general bucket not exhausted) | none |
| Reviews | 11 review writes at one instant | 11th 429, `Retry-After` 6 (one token per 6 s) | none |
| Public route | many `GET /products` without token | never 429 from the API | none |
| Unauthenticated | bad token | 401 as before (auth before limit) | none |

</intent-contract>

## Code Map

- `backend/crates/api/src/auth/mod.rs` -- `Auth` (Default = unconfigured; holds verifier, marker key, accounts, clock) and the `AuthUser` extractor: add `limiter` to `Auth` and call it after `verifier.verify` (uid = `verified.claims.sub`), before `accounts.provision`. Putting the limiter in `Auth` avoids touching every test that builds `AppState`.
- `backend/crates/api/src/config/flags.rs` -- `FlagsCache::snapshot()`; `state.flags` is reachable in the extractor.
- `backend/crates/domain/src/flags/mod.rs` -- `LIMITS`, `Flags::limit(key)` (clamped, default = max). Read-only.
- `backend/crates/api/src/lib.rs` -- `problem()` builder, `prepare_with` (spawn the pruner next to the flags reloader in `main.rs`/startup), `ROUTES`.
- `backend/crates/api/src/main.rs` -- where `spawn_reloader` is started; start the pruner there.
- `backend/openapi/simian.yaml` -- `components.responses.RateLimited` (Problem + required integer `Retry-After`); `/me` get/patch declare 429. Read-only.
- `backend/crates/api/tests/support/auth.rs` -- `auth()`, `state()`, `call_bearer`, `assert_contract`, `MemoryAccounts`, `dead_pool()`; reuse for HTTP tests.

## Tasks & Acceptance

**Execution:**
- `backend/Cargo.toml`, `backend/crates/api/Cargo.toml`, `Cargo.lock` -- add `governor` -- AD-14 names it.
- `backend/crates/api/src/ratelimit/mod.rs` -- `Bucket {General, Orders, Reviews}`, `classify(method, route)`, `UserLimiter` (injected monotonic clock, quotas from `Flags`, rebuild on change, `check(flags, uid, method, route) -> Result<(), Limited{retry_after_secs, bucket}>`, `prune()`), `Limited` → 429 response, `spawn_pruner`. Unit tests for classify, quotas, refill, Retry-After rounding, rebuild on lower limit.
- `backend/crates/api/src/auth/mod.rs` -- `Auth.limiter`; extractor rejection gains the 429 case.
- `backend/crates/api/src/main.rs` -- start the pruner.
- `backend/crates/api/tests/ratelimit.rs` -- HTTP tests for every matrix row through `app()` and a test router for `/orders` and review writes; 429 validated against the contract and `Retry-After` checked.

**Acceptance Criteria:**
- Given one user, when they exceed 30 immediate authenticated calls, then the excess call is 429 `rate_limited` with `Retry-After` (AC-1, AC-2; tests named `story_4_4_ac1_*` / `story_4_4_ac2_*`).
- Given a `ratelimit.*` flag lower than the default, when the user calls, then the lower limit applies; a higher value cannot be set (flags validation, existing) (AC-1).

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 27 findings — high 0, medium 0, low 23, false 4, maybe-false 0
- findings:
  - Blind Hunter
    - `low` `reject` refused write still spends a general token — real, by the spec's design (general first); hits only a client already over its write limit; an atomic two-bucket take adds branches.
    - `low` `reject` changing a limit resets every bucket to full — real, once per owner flag change; carrying per-key state across quotas adds complexity.
    - `low` `reject` classify uses literal route templates — the templates equal the contract's (`/orders`, `/products/{id}/reviews/mine`, `/reviews/{id}/report`) and the router is not nested; stories 5-5/8-4 register them from the same contract.
    - `low` `reject` missing flag key becomes 1/min — unreachable: the four keys are constants from `LIMITS`, and the unit test pins their defaults.
    - `low` `defer` pruner untested and only started by main.rs — see `deferred`.
    - `false` `reject` existing tests share a real-clock limiter and could hit 429 — the whole workspace passed; no existing test sends 30 authenticated calls through one state.
    - `low` `patch` `len()` doc says users, counts buckets — doc corrected.
    - `low` `reject` public-route test weak for `/products` — `/currencies` goes past the burst in the same test, and public handlers never call the limiter.
    - `low` `reject` no refusal metric — not asked by the intent; the `rate_limited` log carries the bucket.
    - `low` `reject` deleted account over its limit gets 429 not 401 — by design (limit before DB work); within limits it still gets 401.
    - `low` `patch` per-replica counting not documented in the module — module doc now says so.
  - Edge Case Hunter
    - `low` `reject` refused write spends general token — same as Blind Hunter row 1.
    - `low` `reject` quota change resets buckets / snapshot flip — same as Blind Hunter row 2; a flip needs a request racing the 60 s reload, once.
    - `low` `reject` deleted user 429 before 401 — same as Blind Hunter row 10.
    - `low` `reject` missing key → 1/min — same as Blind Hunter row 4.
    - `low` `reject` prefixed MatchedPath — same as Blind Hunter row 3.
  - Verification Gap
    - `low` `defer` pruner wiring untested (filed disposition defer) — grouped with Blind Hunter row 5.
    - `low` `reject` rebuild resets limited users — same as Blind Hunter row 2.
    - `low` `reject` general token spent on refused write — same as Blind Hunter row 1.
  - Intent Alignment (descriptive)
    - `low` `reject` limiting lives in the extractor, not per contract route — AD-5's `AuthUser` is the only authentication path; every secured route must use it.
    - `low` `reject` write routes exist only in a test router — they are pending (stories 5-5, 8-4); C-B7 forbids stubs.
    - `low` `reject` reviews bucket covers PUT mine and POST report — recorded assumption; the contract ties `reviews_per_minute` to `putMyReview`.
    - `low` `reject` write buckets are burst 10 on top of general — recorded in the spec's Boundaries and Design Notes.
    - `false` `reject` limiter does not clamp itself — `Flags::limit` clamps and validation drops raises; tested.
    - `low` `reject` keyed by Firebase uid, not users.id — recorded design note; 1:1 for live accounts.
    - `false` `reject` edits outside the touch path — wiring in auth, main, Cargo is required to apply the limit.
    - `false` `reject` flag reload and multi-replica untested — the snapshot swap test covers reload behaviour; multi-replica is accepted by the architecture.

## Design Notes

- Key = Firebase uid, checked before provisioning, so a limited caller costs no DB transaction. AD-14 says "keyed by user id"; the uid identifies the same user 1:1.
- Write calls consume from both the general and their write bucket; the general check runs first.
- Per-replica approximation is accepted by the architecture spine ("Multi-replica concerns").

## Verification

**Commands (from `backend/`):**
- `cargo fmt --all --check` -- expected: clean
- `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean
- `SQLX_OFFLINE=true cargo test -p simian-api --test ratelimit --lib` -- expected: pass
- `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: pass

## Auto Run Result

Status: done

**Summary.** Per-user `governor` token buckets in `backend/crates/api/src/ratelimit/`, checked by the `AuthUser` extractor after ID-token verification and before any database work, keyed by the verified Firebase uid. General bucket 120/min burst 30 on every authenticated call; `POST /orders` (orders bucket) and the review writes `PUT /products/{id}/reviews/mine`, `POST /reviews/{id}/report` (reviews bucket) also take from a 10/min, burst-10 bucket. Values come from the live `ratelimit.*` flags (can only lower; buckets rebuilt on change). Refusal is 429 `rate_limited` problem+json with integer `Retry-After` (rounded up, ≥ 1). A pruner drops full buckets every 60 s. Log: `rate_limited` with `reason_code` = bucket name only.

**Files.**
- `backend/Cargo.toml`, `crates/api/Cargo.toml`, `Cargo.lock` — `governor` 0.10.4, `default-features = false, features = ["std"]`.
- `backend/crates/api/src/ratelimit/mod.rs` — `Bucket`, `classify`, `Limited` (429 response), `MonoClock` (injected clock), `Quotas`, `UserLimiter`, `spawn_pruner`; 8 unit tests.
- `backend/crates/api/src/auth/mod.rs` — `Auth.limiter`; `AuthRejection` is now an enum (401, 429, 503).
- `backend/crates/api/src/config/flags.rs` — `FlagsCache::new` (tests set flags without a DB).
- `backend/crates/api/src/lib.rs`, `main.rs` — module and pruner start.
- `backend/crates/api/tests/ratelimit.rs` (9 HTTP tests, contract-validated 429s), `ratelimit_logs.rs` (C-9 log check), `tests/support/auth.rs`.

**Review.** 2 patches (doc-only, verdict low: `len()` doc, per-replica note), applied directly by the orchestrating agent to save budget; 1 deferred (pruner wiring test); 20 rejected, 4 false — reasons in the triage log. Patched by verdict: low 2.

**Follow-up review recommended: false.** No high or medium patch.

**Verification.** `cargo fmt --all --check` clean; `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test -p simian-api --test ratelimit --test ratelimit_logs --test auth_extractor --test contract_routes --lib` all pass (re-run after the patches); the implementing agent ran `DATABASE_URL=<local postgres:16> SQLX_OFFLINE=true cargo test --workspace --no-fail-fast`, all green.

**Residual risks / for Aglaia (Knowledge Keeper).** `backend/CLAUDE.md` should add a rate-limit section and settle the open line: the API never answers 429 on public routes (edge only). Limits are per replica; a flag change resets all buckets; a refused write still spends a general token; a limited deleted account sees 429 before 401.
