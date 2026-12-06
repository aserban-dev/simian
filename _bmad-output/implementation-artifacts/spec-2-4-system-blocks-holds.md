---
title: 'Per-system holds, throttle events, blocks and simian-seed systems unblock'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '95315020ec848d7f86449f3862200e8a7de3cf64'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/docs/adr/0043-outbound-client-enforces-approval-backoff-and-block-stop.md'
warnings: ['oversized']
deferred: []
---

<intent-contract>

## Intent

**Problem:** `OutboundClient` (story 2-3) retries and honours `Retry-After`, but nothing remembers that a provider throttled or blocked us, so the next call hits it again (S-5, AD-19).

**Approach:** Persist per-system holds, throttle events and blocks in PostgreSQL behind a domain port the client reads uncached on every call; the job runner announces blocks and long holds once; only `simian-seed systems unblock <system>` clears a block.

## Boundaries & Constraints

**Always:** block and hold read from the DB on every `send` (no cache); a failed state read refuses the call (fail closed, `outbound_state_unavailable`); logs only C-9 fields (`event`, `system`, `reason_code`, `retry_at`, `attempt`, `status`, `error_code`); `integrations` keeps depending only on `domain` (the port lives in `domain::systems`, `store::systems` implements it); checked `sqlx::query!` with `.sqlx/` files; tests named `story_2_4_acN_…`, paused time, injected clock/jitter (T-5).

**Never:** automatic unblock, unblock from the API, switching source or changing User-Agent/IP/credentials after a block; alert rules themselves (story 12-5); real job handlers (7-2, 9-1).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Short hold present | hold 20 s left | client waits 20 s in line, then sends | — |
| Long hold present | hold 90 s left | no transport call | `Throttled{retry_at = now+90 s}` |
| Blocked system | `system_blocks` row | no transport call | `Blocked` |
| 429/503 with short wait | `Retry-After: 10`, attempts left | hold upserted to now+max(10 s, backoff); waits; retries | — |
| 429/503 long wait | `Retry-After: 120` | hold upserted to now+120 s, throttle event recorded | `Throttled{retry_at}` |
| 429 outlasting retries | 429 on the last attempt | hold upserted, throttle event recorded | `Throttled{retry_at = hold}` |
| 503 outlasting retries | 503 on the last attempt | hold upserted, no event | last response `Ok(503)` (as 2-3) |
| 3rd throttle event in 10 min | 2 earlier events | block `throttle_repeated` | `Blocked` |
| 403 / 451 | any system | block `http_403` / `http_451` | `Blocked` |
| 401 on credential exchange | `google_oauth_token` | block `credential_rejected` | `Blocked`; 401 elsewhere is returned as a response |
| State store down | status read fails | no transport call | `StateUnavailable` |
| Unblock | `simian-seed systems unblock fcm` | row deleted, prints `system unblocked fcm`; not blocked prints `system not blocked fcm`; unknown name → `system_unknown`, exit 1 | — |

</intent-contract>

## Code Map

- `backend/crates/integrations/src/http/mod.rs` -- `OutboundClient::send` loop (l.321-415): add state read after `check`, hold/block handling on 401/403/429/451/503; new `OutboundError::{Blocked, StateUnavailable}`; `new` and `with_parts` take `Arc<dyn SystemState>`.
- `backend/crates/integrations/src/http/retry.rs` -- `backoff`, `MAX_INLINE_WAIT` (60 s) reused.
- `backend/crates/integrations/src/http/policy.rs` -- add `credential_exchange` (true only for `GoogleOauthToken`).
- `backend/crates/integrations/src/http/tests.rs` -- `client_with` (l.95) builds via `with_parts`: add an in-memory fake state; l.505 and `qa_tests.rs` l.122 call `OutboundClient::new`.
- `backend/crates/domain/src/systems.rs` -- `System`; add `System::parse`, `BlockReason`, `SystemStatus`, the `SystemState` port (boxed futures, dyn-compatible), `THROTTLE_WINDOW` 10 min / `THROTTLE_LIMIT` 3.
- `backend/crates/domain/src/alerts.rs` (new) -- `AlertEvent` enum: `external_system_blocked`, `external_system_throttled`, `job_stuck`, `firebase_deletion_overdue`.
- `backend/migrations/0005_systems.sql` (new) -- `system_holds`, `system_blocks`.
- `backend/crates/store/src/systems/mod.rs` (new) -- owns `system_holds`, `system_blocks` and `system_throttle_events` (C-B2: insert, count and `prune_throttle_events`, moved from `store::jobs` in review round 2); `PgSystemState` implements the port; `unblock`, `announce_blocks`, `announce_holds`.
- `backend/crates/api/src/jobs/mod.rs` -- `Runner::announce_once` called each poll in `spawn`.
- `backend/crates/seed/src/{main.rs,lib.rs}`, `backend/crates/seed/src/systems/mod.rs` (new) -- `systems unblock`, `SeedError::Outbound` → exit 3.
- `backend/.sqlx/` -- hand-written offline metadata (no PostgreSQL available locally).

## Tasks & Acceptance

**Execution:**
- `backend/migrations/0005_systems.sql` -- create `system_holds(system PK, hold_until, long_hold, announced_at)` and `system_blocks(system PK, since, reason_code CHECK, announced_at)` -- AC-1/2/3 storage.
- `backend/crates/domain/src/{systems.rs,alerts.rs,lib.rs}` -- port, reasons, `should_block(count)`, alert enum with unit tests -- pure rules.
- `backend/crates/store/src/systems/mod.rs`, `store/src/lib.rs` -- queries and `PgSystemState` -- C-B5.
- `backend/crates/integrations/src/http/{mod.rs,policy.rs,tests.rs,qa_tests.rs}` -- client behaviour from the matrix plus tests with a fake state -- AC-1/2.
- `backend/crates/api/src/jobs/mod.rs` -- announce blocks/long holds once -- AC-3.
- `backend/crates/seed/...` -- unblock command and exit 3 -- AC-4.
- `backend/CLAUDE.md` -- document the layer table.

**Acceptance Criteria:**
- Given a 429/503, when the client handles it, then `system_holds` holds `max(existing, now + max(Retry-After, backoff))`, waits ≤ 60 s in line and returns `Throttled{retry_at}` above (AC-1).
- Given 403/451, 401 on `google_oauth_token`, or a third throttle event in 10 minutes, then a `system_blocks` row exists and every later `send` returns `Blocked` without I/O (AC-2).
- Given an unannounced block or long hold, when the runner polls, then it logs `external_system_blocked {system, reason_code}` / `external_system_throttled {system, retry_at}` once (AC-3).
- Given a block, when `simian-seed systems unblock <system>` runs, then the row is gone; `SeedError::Outbound` for `Blocked`/`NotApproved`/`Throttled` exits 3 with a message naming the system (AC-4).

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 0 findings — high 0, medium 0, low 0, false 0, maybe-false 0
- findings: none. The four step-04 review layers did not run because the run's $5 budget could not cover them. Only the parent session reviewed the diff, by hand: SQL, client loop and the seed literal fix. Stage 7 (Filofteia (Code Reviewer), Veronel (Security & Compliance)) reviews the diff.

### 2026-12-06 — Stage 7 round 1 feedback (dev round 2)
- CR-1 (blocker, C-B2): `system_throttle_events` had two owning modules. Fixed: `prune_throttle_events` moved from `store::jobs` to `store::systems` (same SQL text, so the `.sqlx/` file is unchanged); the reaper calls `simian_store::systems::prune_throttle_events`; `store::jobs` now owns only `jobs`. This matches ARCHITECTURE-SPINE AD-2, which names `systems` the owner of `system_throttle_events`.
- CL-2 (minor, C-7): `OutboundClient::block` takes `status: u16`; the `unwrap_or(0)` sentinel is gone.
- CL-3 (minor): the `backend/CLAUDE.md` pitfall now names the DB-backed tests that exist.
- CL-1 (minor, C-7): rejected for now. An unknown stored `reason_code` still refuses the call as `http_403`; `simian-store` has no `tracing` dependency to log it, and the table CHECK allows only the four known codes.

## Design Notes

Hold rows carry `long_hold` (some upsert since the hold began asked > 60 s) so a poll every 30 s cannot miss a 70 s hold; an upsert on an expired row starts a new hold (resets `long_hold`, `announced_at`). Announcing is one `UPDATE … SET announced_at = now() WHERE announced_at IS NULL … RETURNING`, so replicas announce once. Times cross the store boundary as seconds (`make_interval(secs => $n)`, `EXTRACT(EPOCH …)`), like `store::jobs`. The seed makes no outbound call yet; `SeedError::Outbound` is the path story 11-1 uses.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean.
- `cd backend && SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all non-DB tests pass (DB tests need `DATABASE_URL`).

## Auto Run Result

- Summary: per-system holds, throttle events and blocks are stored in PostgreSQL behind the `domain::systems::SystemState` port, which `store::systems::PgSystemState` implements. `OutboundClient::send` reads block and hold state uncached on every call and fails closed when the read fails. Every 429/503 upserts the hold, holds of up to 60 s are waited in line, and longer ones return `Throttled { retry_at }`. 403/451, a 401 on `google_oauth_token`, or a third throttle event in 10 minutes blocks the system. The runner's `announce_once` logs `external_system_blocked` and `external_system_throttled` once each. `domain::alerts::AlertEvent` is defined. `simian-seed systems unblock <system>` is the only way to clear a block, and `SeedError::Outbound` exits 3 naming the system.
- Files changed:
  - `backend/migrations/0005_systems.sql`: the two new tables.
  - `backend/crates/domain/src/{systems.rs,alerts.rs,lib.rs}`: the port, `BlockReason` and the throttle rule.
  - `backend/crates/store/src/{lib.rs,systems/mod.rs}`: the SQL and `PgSystemState`.
  - `backend/.sqlx/`: 7 hand-written query files.
  - `backend/crates/integrations/src/http/{mod.rs,policy.rs,tests.rs,qa_tests.rs}`: client behaviour and its tests.
  - `backend/crates/api/src/jobs/mod.rs`: `announce_once`.
  - `backend/crates/api/tests/systems.rs` and `backend/crates/seed/tests/systems.rs`: DB tests.
  - `backend/crates/seed/src/{lib.rs,main.rs,systems/mod.rs}`: the unblock command and exit 3.
  - `backend/CLAUDE.md`: docs.
- Review findings: no step-04 review layers ran (see the triage log), so no patches, deferrals or rejections came from them. The verification run itself found one failure and it was fixed: the seed sources contained a `postgres://` literal, which failed the story 1-5 acceptance scan.
- Follow-up review recommended: false.
- Verification:
  - `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean.
  - `SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` passes all 20 non-DB story_2_4 tests, every unit test and every static test.
  - The DB-backed tests, old and new, fail only because `DATABASE_URL` is unset, since no PostgreSQL was available locally.
- Verification (dev round 2): fmt and clippy are clean. `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` against a local `postgres:16` container passes every test binary, DB-backed ones included. `cargo check --workspace --all-targets` with `SQLX_OFFLINE=false` against a database migrated with `migrations/*.sql` compiles every checked query.
- Residual risks:
  - `cargo sqlx prepare --workspace --check` was not run (sqlx-cli is not installed locally). Every query compiled online against the migrated schema instead.
  - When writing a block fails, the error is logged and only that call is refused.
  - Throttle events stay in place after an unblock.
  - No API code builds `PgSystemState` yet.
