# 0032. Send delivery notifications and retry deletions from an in-process job runner over a PostgreSQL `jobs` table

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4 (amended in round 2 for review finding SEC-5)
- **Rules touched:** C-8, FR-10.AC-10, FR-25.AC-4, FR-37 (OQ-1), FR-35.AC-1, NFR-C1

## Context

Stage progression has no background job (FR-25.AC-4), yet FCM delivery notifications must arrive within 15 minutes of each stage time and never twice (FR-37.AC-1/2). FR-37.AC-3 / OQ-1 leaves the trigger to stage 4. Firebase user deletion also needs retries with backoff (FR-10.AC-10). Spine AD-7.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. On-device local notifications scheduled from the timestamps | No server work | Not FCM; misses the user's other devices; ignores a preference changed elsewhere; survives sign-out unless cancelled |
| B. Azure Service Bus scheduled messages + a consumer | Managed delays | New paid resource and external system; still needs a consumer |
| C. `jobs` table written in the order transaction, polled by the API process with `FOR UPDATE SKIP LOCKED` | No new system; transactional with its cause; safe for >1 replica | Polling load (trivial at this scale); depends on the replica running (min replicas = 1) |

## Decision

Option C. `jobs(id, kind, run_at, payload jsonb, state, attempts, last_error_code, claimed_at)`. The runner polls every 30 s. It claims (`state = sending`, `claimed_at = now`), commits, calls the integration through the outbound client, then records the result. Each kind declares its delivery semantics in one table in code, `domain::jobs::semantics(kind)`, and the runner and the reaper both read it:

| Kind | Semantics | On failure | Reaper (`sending` older than 10 min) |
|---|---|---|---|
| `push_stage` (three per order) | at most once (FR-37.AC-2) | `failed`, never re-sent | `failed`, logs `job_stuck` |
| `firebase_delete_user` | at least once, until success (FR-10.AC-10) | back to `pending`, `run_at` + backoff | back to `pending` with backoff, logs `job_stuck` |
| `apple_revoke` (ADR 0044) | at least once, until success (FR-10.AC-7) | back to `pending`, `run_at` + backoff | back to `pending` with backoff, logs `job_stuck` |
| `apple_exchange_revoke` (ADR 0044, round 3) | at least once, until success or the code's 5-minute expiry; then `apple_revoke_unavailable` | back to `pending`, `run_at` + backoff | back to `pending` with backoff, logs `job_stuck` |
| `marker_expire` | at least once (local, idempotent) | back to `pending` | back to `pending` |

A job whose system is held (`Throttled`, ADR 0043) goes back to `pending` at `retry_at` without spending an attempt. The runner also prunes `system_throttle_events` older than 24 h and announces new blocks and long holds (ADR 0043).

At-least-once kinds have no attempt cap. Their backoff is exponential with full jitter, capped at 1 h, or later when the outbound client returns a `retry_at` (ADR 0043). They must be idempotent: Identity Toolkit `USER_NOT_FOUND` counts as success, and Apple answers 200 for a token already revoked. A job whose system is switched off or blocked goes back to `pending` without spending an attempt. The sender re-reads the preference and devices at send time. Deleting a user cascades away their pending `push_stage` jobs. A `firebase_delete_user` or `apple_revoke` job older than 24 h and not done logs `firebase_deletion_overdue` or `apple_revoke_overdue` once a day, and a Log Analytics alert rule mails the owner.

## Consequences

- Stage progression stays pure (ADR 0033); jobs never write order data.
- FCM sends need the FCM HTTP v1 API service account in Key Vault.
- A crash between send and commit can drop one notification. That is accepted over sending it twice. A crash during a deletion or revocation job only delays it: the reaper returns it to `pending`.
- A test asserts every job kind has an entry in `semantics(kind)`, and that the reaper never marks an at-least-once kind `failed`.

## Compliance

The job payload holds ids only, plus the raw UID for `firebase_delete_user` while pending (ADR 0031). No job data is logged beyond C-9 fields. FCM is already a listed external system.
