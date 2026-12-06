---
title: 'In-process PostgreSQL jobs runner with per-kind semantics and reaper'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'd9e27ba6bd35a4b4ffe19fa57d407891c8d15d5a'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/backend/CLAUDE.md']
warnings: ['oversized']
deferred:
  - summary: >-
      Late runner apply after reaper reclaim can act on a row another claim owns (guard lacks claimed_at).
    evidence: |-
      delete/mark_failed/reschedule match only id and state='sending'; fix needs claimed_at or a claim token in the guard, which needs the sqlx time feature.
    location: >-
      backend/crates/store/src/jobs/mod.rs
    severity: medium
  - summary: >-
      No per-handler timeout, panic supervision or graceful-shutdown drain for the runner task.
    evidence: |-
      run_once awaits handlers serially; spawn JoinHandle is dropped in main.rs. No handlers exist until stories 7.2 and 9.1.
    location: >-
      backend/crates/api/src/jobs/mod.rs
    severity: medium
  - summary: >-
      DB-backed job tests and hand-written .sqlx metadata have never run against PostgreSQL; no CI job or gate runs cargo tests.
    evidence: |-
      No PostgreSQL in the build environment; run DATABASE_URL=... SQLX_OFFLINE=true cargo test --workspace and cargo sqlx prepare --check. Adding a backend CI job is an owner action.
    severity: medium
  - summary: >-
      user_id ON DELETE CASCADE FK (and a user_id index) must be added by the story that creates users.
    evidence: |-
      No users table exists yet; noted in 0002_jobs.sql.
    location: >-
      backend/migrations/0002_jobs.sql
    severity: medium
  - summary: >-
      failed rows have no retention; job_failed/job_retry logs and spawn loop are not asserted by tests.
    evidence: |-
      Reviewers (blind, edge-case, verification-gap) found no cleanup path and no log/spawn assertions.
    severity: low
---

<intent-contract>

## Intent

**Problem:** Deferred outbound work (push notices, Firebase deletions, marker expiry) needs one runner with correct retry semantics per kind (AD-7, ADR 0032); none exists.

**Approach:** A `jobs` table, pure per-kind rules in `domain::jobs`, checked SQL in `store::jobs`, and a runner plus reaper in `api::jobs` spawned by `main`, polling every 30 s.

## Boundaries & Constraints

**Always:** `domain::jobs::semantics(kind)` is the only place that knows a kind's delivery semantics; runner and reaper read only it (AC-2). Claim (`state='sending'`, `claimed_at`) is committed before a handler runs, using `FOR UPDATE SKIP LOCKED` (AC-1). Logs use only C-9 fields (`event`, `job_kind`, `job_id`, `attempt`, `error_code`). SQL only as `sqlx::query!` in `store::jobs` (C-B5). Time and jitter are injectable for tests (T-5).

**Never:** No real job handlers (7.2, 9.1 add them); no `firebase_deletion_overdue` alert, no block/throttle alert logging (2.4); no `users` table (4.x); no new crates beyond enabling sqlx `json`/`uuid` features.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Success | any kind, handler `Done` | row deleted | none |
| At-most-once fails | `push_stage`, `Failed` | `state='failed'`, never re-claimed | log `job_failed` |
| At-least-once fails | `marker_expire`/`firebase_delete_user`, `Failed{retry_after}` | `pending`, `attempts+1`, `run_at = now + retry_after` or full-jitter backoff (cap 1 h); no attempt cap | log `job_retry` |
| System unavailable | any kind, `Unavailable{retry_after}` | `pending`, attempts unchanged, `run_at = now + retry_after` (or next poll) | none |
| No handler for kind | registry lacks kind | treated as `Unavailable` | none |
| Stuck | `sending`, `claimed_at` > 10 min ago | at-most-once → `failed`; at-least-once → `pending` with backoff | log `job_stuck` |
| Throttle events | rows older than 24 h | deleted by the reaper | none |

</intent-contract>

## Code Map

- `backend/migrations/0001_baseline.sql` -- only migration; add `0002_jobs.sql`.
- `backend/crates/store/src/lib.rs` -- `StoreError`, `ping` timeout pattern to mirror; add `pub mod jobs`.
- `backend/.sqlx/` -- offline query metadata; one JSON per `query!` (hash = sha256 of query text).
- `backend/crates/api/src/lib.rs`, `main.rs` -- `AppState{pool, db_timeout}`; spawn runner after `prepare`.
- `backend/crates/api/src/telemetry.rs` `ALLOWED_FIELDS` -- includes `job_kind`, `job_id`, `attempt`, `error_code`.
- `backend/crates/domain/src/lib.rs` -- empty pure crate; add `pub mod jobs`.
- Architecture spine AD-7 (jobs), AD-19 (`system_throttle_events(system, at)`).
- Environment: no PostgreSQL server, Docker daemon or `sqlx-cli` here, so `cargo sqlx prepare` cannot run. Write each `.sqlx/query-<sha256>.json` by hand (same shape as the existing file; `hash` = sha256 hex of the exact query string; `type_info` names like `Int8`, `Text`, `Jsonb`, `Int4`, `Uuid`, `Float8`; `parameters.Left`; `nullable` per column), e.g. with a throwaway generator script under `backend/target/`. Keep queries few and use `"col!"` overrides. Build with `SQLX_OFFLINE=true` and `cargo --offline`; enabling sqlx `json`/`uuid` must not need new downloads.

## Tasks & Acceptance

**Execution:**
- `backend/migrations/0002_jobs.sql` -- `jobs` table (id bigint identity, kind CHECK, run_at, payload jsonb, attempts, state CHECK, claimed_at, user_id uuid NULL), due index; `system_throttle_events(system, at)` -- AC-1, AC-4
- `backend/crates/domain/src/jobs/mod.rs` -- `JobKind`, `Delivery`, `semantics`, `Outcome`, `Transition`, `decide`, `reap`, `backoff`, constants, unit tests -- AC-2, AC-3, AC-4
- `backend/crates/store/src/jobs/mod.rs` -- `claim_due`, `delete`, `mark_failed`, `reschedule`, `claim_stuck`, `enqueue`, `prune_throttle_events` -- AC-1, AC-3, AC-4
- `backend/crates/api/src/jobs/mod.rs` -- `JobHandler` trait, `Runner{handlers, jitter}`, `run_once`, `reap_once`, `spawn` (30 s interval) -- AC-1..AC-4
- `backend/crates/api/tests/jobs.rs` -- `sqlx::test` runner/reaper tests and an AC-2 source check -- AC-1..AC-4

**Acceptance Criteria:**
- Given due pending jobs, when two claims run concurrently, then each job is claimed by exactly one and is `sending` with `claimed_at` before its handler runs (AC-1).
- Given the runner and reaper sources, when scanned, then they never name a `JobKind` variant's delivery semantics themselves (AC-2).
- Given the I/O matrix rows, when `run_once` runs, then the table states match (AC-3).
- Given stuck rows and old throttle events, when `reap_once` runs, then they match the matrix and `job_stuck` is logged (AC-4).

## Design Notes

Backoff: full jitter, `delay = jitter * min(1 h, 30 s * 2^attempts)`, saturating so huge attempt counts stay at the cap. Delays are passed to SQL as seconds (`now() + make_interval(secs => $n)`), so the store needs no time crate. The FK `user_id REFERENCES users ON DELETE CASCADE` is added by the story that creates `users` (assumption; no `users` table exists yet).

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` -- clean
- `cd backend && SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- non-DB tests pass; DB tests need `DATABASE_URL`

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 33 findings — high 0, medium 9, low 11, false 4, maybe-false 9
- findings (grouped by root cause; each reviewer row maps to one group):
  - `medium` `defer` Stale claim guard (blind 1, edge 1-2, gap other-1) — needs claimed_at/claim token in store guards; deferred.
  - `medium` `defer` Handler timeout / panic / shutdown / serial batch (blind 2-4, edge 3-5) — no handlers exist yet; deferred to 7.2/9.1.
  - `medium` `patch` Handler retry_after hint uncapped (blind 5, edge 7, intent 1h-cap) — Failed hint now capped at BACKOFF_CAP, unit test added.
  - `low` `patch` job_retry logs pre-increment attempt (blind 7) — logs attempts+1.
  - `medium` `defer` DB tests and .sqlx never run (gap 1, blind 12, intent verification) — environment has no PostgreSQL; owner CI action.
  - `medium` `defer` Missing users FK/cascade (intent cascade, blind 11) — no users table yet.
  - `low` `defer` failed-row retention, log/spawn assertions, extra test cases (blind 8-10, edge 11, gap 2-3) — deferred.
  - `maybe-false` `reject` Unknown-kind branches (blind 6, edge 9, gap other-2) — unreachable under the kind CHECK constraint.
  - `maybe-false` `reject` claim timeout after commit (edge 6) — reaper recovers it after 10 min per semantics; if true only low.
  - `low` `reject` enqueue NaN delay (edge 8), prune error masks stuck count (edge 10) — internal callers only; fix adds guards.
  - `false` `reject` Cargo.lock new crates (blind 11) — feature edges only, offline build succeeded with no downloads.
  - `false` `reject` docs/privacy registers (blind 13) — Aglaia (Knowledge Keeper) updates docs at stage 9; payload holds no data yet.
  - `false` `reject` main.rs/tests outside touches (intent) — supporting wiring required by AC-1.
  - `false` `reject` held-at-retry_at not tied to system tables (intent) — tables arrive in 2.4; Unavailable outcome carries retry_after.

## Auto Run Result

- Summary: `jobs` + `system_throttle_events` migration; `domain::jobs` (kinds, `semantics`, `decide`, `reap`, full-jitter backoff capped 1 h); `store::jobs` checked queries with timeouts; `api::jobs` runner/reaper spawned from `main` every 30 s.
- Files: `backend/migrations/0002_jobs.sql`; `backend/crates/{domain,store,api}/src/jobs/mod.rs`; `backend/crates/api/tests/jobs.rs`; `backend/crates/api/src/main.rs` (spawn); `backend/.sqlx/*.json` (hand-written); `Cargo.toml`/`Cargo.lock` (sqlx json, uuid features).
- Review: 2 patches (1 medium, 1 low), 5 deferred groups, rest rejected as logged above.
- Follow-up review recommendation: false (one medium patched, no high).
- Verification: `cargo fmt --check` clean; `cargo clippy --offline --all-targets -D warnings` clean; domain unit tests (7) and non-DB tests pass. All `#[sqlx::test]` tests (new and existing) fail without `DATABASE_URL`, no PostgreSQL available.
- Residual risks: SQL and `.sqlx` metadata never executed against PostgreSQL; matrix rows "no handler" and throttle prune are covered only by DB tests that did not run.
