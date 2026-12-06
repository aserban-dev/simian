# Epic 2 Context: External-system guardrails and kill switches

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

No code may contact an external system that is not `Approved` in the source register, every integration can be switched off without a deploy, and all deferred outbound work runs through one in-process job runner. A failing, blocked or unapproved system degrades only its own feature.

## Stories

- Story 2.1: Config contract
- Story 2.2: Flags table, config endpoint and flags CLI
- Story 2.3: Shared outbound HTTP client
- Story 2.4: System blocks, holds and owner alerts
- Story 2.5: Job runner
- Story 2.6: Mobile integration gate

## Requirements & Constraints

- Kill switches: one `systems.<system>.enabled` flag per backend `System` variant (a test fails if a variant has none); a client key is forced `false` by `GET /config` when its adapter's register rows are not `Approved`. Limit keys (`ratelimit.*`, `systems.<system>.rate`) can only lower limits.
- A switched-off integration returns 503 `unavailable` for requests needing it; jobs wait as `pending`.
- Only `simian-seed systems unblock <system>` clears a block; no automatic unblock, no switching source, no IP/User-Agent/credential changes to evade a block.
- Outbound-client logs carry only C-9 fields (never URLs, headers, bodies).

## Technical Decisions

**Job runner (story 2.5, AD-7, ADR 0032) - details to follow exactly**

- Touches: `backend/migrations/`, `backend/crates/domain/src/jobs/`, `backend/crates/store/src/jobs/`, `backend/crates/api/src/jobs/`. Depends only on 1-1-backend-scaffold.
- Table: `jobs(kind, run_at, payload, attempts, state, claimed_at, user_id NULL)`. `user_id` is an FK to `users` with `ON DELETE CASCADE` for user-tied jobs; `firebase_delete_user` is written with no `user_id`. Each table has one owning `store` module (`store::jobs`); other modules use its functions only. Business rules (semantics, backoff) are pure functions in `domain` with unit tests.
- Jobs are written in the same transaction as their cause. Jobs never change order data. Stage progression is not a job.
- Runner: API process polls every 30 s with `FOR UPDATE SKIP LOCKED`, claims (`state=sending`), commits, calls the integration, then records the result. `SKIP LOCKED` keeps multiple replicas safe.
- Per-kind semantics are declared in one place, `domain::jobs::semantics(kind)`; the runner and reaper read only it.
  - At most once: only `push_stage`. On failure it is marked `failed` and never re-sent. Reaper marks it `failed` if still `sending` after 10 minutes. The sender reads the user's preference and devices at send time. `POST /orders` (story 5.5) writes three `push_stage` jobs at `shipped_at`, `out_for_delivery_at`, `delivered_at`.
  - At least once, until success: `firebase_delete_user` and `marker_expire`. On failure, and when the reaper finds one `sending` after 10 minutes, the job returns to `pending` with exponential backoff and full jitter (cap 1 h, or the outbound client's `retry_at`). No attempt cap. Handlers are idempotent: `USER_NOT_FOUND` from Identity Toolkit counts as success. Each job row is deleted on success; the deletion marker expires 1 hour after Firebase deletion succeeds.
  - A job whose system is switched off, held or blocked goes back to `pending` without spending an attempt; a held one at `retry_at` (from `Throttled { retry_at }`).
- Reaper: logs `job_stuck` in both stuck cases; also prunes `system_throttle_events` older than 24 h.
- A `firebase_delete_user` job still pending after 24 h logs `firebase_deletion_overdue` once a day (alert rule mails owner).
- Account deletion (`DELETE /me`, AD-6) is one transaction: cascade-delete user rows including the user's jobs, recompute ratings, insert deletion marker, insert a `firebase_delete_user` job (its payload is the only place the raw UID survives).
- Per-poll alert logging (story 2.4): the runner logs `external_system_blocked {system, reason_code}` once per unannounced block (then sets `system_blocks.announced_at`) and `external_system_throttled {system, retry_at}` once per hold longer than 60 s. A test ties alert rules to the backend `alerts` event enum (`domain/src/alerts.rs`).

**Flags (2.1, 2.2, AD-15)**: `flags(key, value jsonb)` changes only via `simian-seed flags set`; the API reloads every 60 s. Client key family: `auth.enabled`, `auth.providers.{google,facebook,apple}`, `maps.enabled`, `push.enabled`, `tips.enabled`, `reviews.write_enabled`, `images.enabled`, `integrity.enabled`; a test fails if an adapter has no key. `auth.enabled` off runs the app as guest.

**Outbound client (2.3, AD-16)**: `integrations::http::OutboundClient` (reqwest) is the only HTTP client constructor in backend and `simian-seed` (lint test). Each call names a `System` variant tied to exactly one `docs/source-register.md` row; `build.rs` embeds the register. Before I/O it checks (1) approval in every environment, (2) switch, block and hold (block/hold read uncached from DB each call), (3) `https` on exactly the pinned host (subdomains only for image sources and `r2_upload`); no redirects, no proxy, fixed honest `User-Agent`. Finite connect/request timeouts per variant. Retries (connection errors, 408, 429, 5xx; idempotent only): exponential backoff with full jitter, base 500 ms, cap 30 s, 4 attempts; `Retry-After` honoured (larger of it and backoff). Dev-only variants (`dummyjson`, `fakestoreapi`, `lorem_picsum`) compile only under the `dev-sources` feature.

**Holds and blocks (2.4, AD-19)**: every 429/503 upserts `system_holds(system, hold_until)` = `max(hold_until, now + max(Retry-After, backoff))`. Holds <= 60 s are waited in line; longer return `Throttled { retry_at }`. Block (`system_blocks(system, since, reason_code, announced_at)`) on 403/451, 401 on credential exchange, or a third throttle event in 10 minutes (`system_throttle_events(system, at)`; event = 429 outlasting retries or hold > 60 s). `simian-seed` aborts with exit code 3 naming the system (and `retry_at`) on `Blocked`, `NotApproved` or `Throttled`.

**Mobile gate (2.6, AD-21)**: `gen_approvals.dart` generates committed `approvals.g.dart` from the register (stale test). `IntegrationGate.enabled(adapter)` true only when all named rows are `Approved` and the key/compiled default is on. `/config` cached 5 min in the `catalogue` scope; no cache means flavor defaults. Remove `FirebaseInitProvider`; Messaging auto-init off; Facebook auto-init, app events, advertiser ID off; build test checks merged manifest and `Info.plist` per flavor.

## Cross-Story Dependencies

- 2.1 depends on 1.3; 2.2 on 2.1 and 1.5; 2.3 on 2.2; 2.6 on 2.2 and 1.2.
- 2.5 depends only on 1.1 and is built before 2.4; 2.4 depends on 2.3 and 2.5 (runner emits block/throttle logs and prunes throttle events; 2.5 must leave a hook or tolerate absent `systems` tables until 2.4 lands).
- Later consumers of the runner: 7.2 (`push_stage` sender), 9.1 (`firebase_delete_user`, `marker_expire`), 5.5 (writes `push_stage` jobs), 12.5 (alert rules).
