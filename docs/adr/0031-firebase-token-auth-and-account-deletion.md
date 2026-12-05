# 0031. Verify Firebase ID tokens in one extractor that checks the deletion marker first, and delete accounts in one transaction plus a durable job

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-9, S-9, FR-2.AC-3, FR-5, FR-8, FR-10, NFR-S3, NFR-S4, NFR-P1, NFR-P5

## Context

The API trusts only Firebase ID tokens (FR-8) and creates users lazily (FR-5). A deleted user's still-valid token must never re-create a row (FR-10.AC-9). Firebase deletion may fail and must be retried, with an alert after 24 h (FR-10.AC-10). Apple tokens must be revoked (FR-10.AC-7). Spine AD-5, AD-6.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Axum extractor: JWKS verify → HMAC marker check → `INSERT … ON CONFLICT DO NOTHING`; deletion in one transaction that also writes the marker and a `firebase_delete_user` job | Single code path; race-free; deletion survives a Firebase outage | Raw UID kept in the job until it succeeds |
| B. Call Firebase deletion synchronously in `DELETE /me` | No job table | An outage blocks deletion or leaves partial state |
| C. Server-side Apple revocation | Server retries; works on Android | Needs an Apple refresh token, so the code must be exchanged at sign-in (decided in ADR 0044) |

## Decision

Option A. Apple revocation runs on the server for iOS and Android users alike, from an `apple_revoke` job retried until success (ADR 0044, which supersedes option C's rejection and the round-1 client-side revocation). The marker is `HMAC-SHA-256(marker_key, uid)` plus `deleted_at`. It expires 1 h after the Firebase deletion job succeeds (a `marker_expire` job, ADR 0032). `marker_key` lives in Key Vault. Token checks are `iss = https://securetoken.google.com/<project_id>`, `aud = <project_id>`, a non-empty `sub`, `exp` and `iat`, with the project id per environment. The marker check and lazy provisioning run in one transaction that holds `pg_advisory_xact_lock` on the marker hash. `DELETE /me` takes the same lock, so a request that passed the check cannot re-create the row after deletion (FR-10.AC-11(a)). All user-owned tables, including user-tied `jobs`, cascade from `users`. The `firebase_delete_user` job has no `user_id`, is at-least-once and retried with backoff until it succeeds, even after a crash mid-call (ADR 0032), and its row is deleted on success. Ratings of affected products are recomputed in the same transaction.

## Consequences

- Every user-scoped query takes `user_id` from `AuthUser`; not-owned resources return 404 (FR-28.AC-4).
- JWKS is fetched through the shared outbound client (ADR 0040), cached per `Cache-Control`.
- Firebase Admin user deletion uses the Identity Toolkit REST API with a service-account credential from Key Vault.
- The FR-10.AC-11 tests (a)–(c) are integration tests against a real PostgreSQL with a fake Firebase adapter.

## Compliance

S-9 / NFR-P1: the raw UID is stored after deletion only in the pending job row, for as long as the job is pending. The marker holds no personal data. Logs carry `uid_hash` (a separate HMAC log key), never the UID (C-9). The Apple revocation path (ADR 0044) keeps guideline 5.1.1(v) on both platforms.
