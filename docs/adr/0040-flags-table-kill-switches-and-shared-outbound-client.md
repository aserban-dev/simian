# 0040. Keep kill switches and limits in a `flags` table served by `GET /config`, and route every outbound call through one shared client

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4 (amended in round 2 for review finding SEC-4, and in round 3 for SEC-7 and SEC-15)
- **Rules touched:** C-5, C-8, C-12, S-8, I-9, FR-4.AC-5, FR-27.AC-4, FR-61.AC-3, NFR-S6

## Context

Every external integration needs a kill switch that the app and API reload without a deploy (NFR-S6, S-8, I-9). Every outbound call must go through one shared client that enforces the S-rules (C-12). Spine AD-15, AD-16. The client's S-1 to S-5 enforcement is ADR 0043.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Firebase Remote Config | Managed, client SDK | The client only, so the server needs a second mechanism; a new data flow to review |
| B. Container App env vars / Key Vault secrets | No new table | A change needs a new revision (a restart), which is close to a deploy |
| C. `flags` table changed by `simian-seed flags set`, reloaded by the API every 60 s, exposed by public `GET /config` | One source for server and client; auditable; no new system | Owner uses a CLI, not a UI |

## Decision

Option C. There are two families of keys, and both are complete by construction:

1. **Server: one key per backend `System` variant**, `systems.<system>.enabled`, read by `OutboundClient` before every call. A test enumerates the `System` enum and fails if a variant has no key and default. The variants are `firebase_jwks`, `appcheck_jwks`, `google_oauth_token`, `identity_toolkit`, `fcm`, `geocoding`, `apple_id`, `r2_upload` (seed) and one per image source (seed). An off system is refused without network I/O, and its feature degrades for that feature only:
   - `firebase_jwks` off: authenticated endpoints return 503 `unavailable`; public reads still work.
   - `appcheck_jwks` off: gated endpoints return 503 `unavailable` while integrity is on.
   - `identity_toolkit` or `google_oauth_token` off: `firebase_delete_user` and `push_stage` jobs wait as pending. Simian data deletion still completes, and overdue alerts still fire.
   - `fcm` off: no push is sent.
   - `geocoding` off: address save works without coordinates.
   - `apple_id` off: Apple token capture returns 503 and `apple_revoke` jobs wait as pending.
   - `r2_upload` or an image source off: the seed run aborts and names the system.
2. **Client: one key per mobile adapter** in `core/integrations/`, served by `GET /config`: `auth.enabled`, `auth.providers.{google,facebook,apple}`, `maps.enabled`, `push.enabled`, `tips.enabled`, `reviews.write_enabled`, `images.enabled` and `integrity.enabled`. A test fails if an adapter has no key. Each adapter is also gated on its register rows (ADR 0045).
   - `auth.enabled` off: the app runs as a guest, with no Firebase Auth call and no token refresh; the `user` scope is kept, not cleared (ADR 0045).
   - `images.enabled` off: the app loads no image from the CDN and shows the placeholder.
   - `integrity.enabled` off: the app makes no App Check call, and the server's App Check layer stops enforcing. One key drives both, so the client and server cannot disagree.

`ratelimit.*` and `systems.<system>.rate` only lower limits. The client caches `/config` for 5 minutes and falls back to per-flavor compiled defaults when nothing is cached. The server enforces its own switches whatever the client does. In the backend, `integrations::http::OutboundClient` is the only reqwest constructor (lint test).

## Consequences

- `simian-seed` gains `flags`, `systems unblock`, `reviews list-reported`, `reviews remove` and `reviews block-user` subcommands (FR-17.AC-5/8).
- Image-source throttles (FR-61.AC-3) are the `System` limits in the same client (ADR 0043).
- Provider SDK start-up traffic is suppressed until the adapter's gate passes (ADR 0045): Firebase core is initialised only by its adapter, and SDK auto-init is off.

## Compliance

Implements S-8, NFR-S6 and C-12. Approval (S-1) is enforced against the register in every environment, not by flags: by `OutboundClient` for server variants (ADR 0043) and by `IntegrationGate` for mobile adapters, whose compiled defaults are also tested (ADR 0045). `GET /config` forces a client key off when its rows are not `Approved`. On both sides a flag or default can turn an approved system off, never turn an unapproved one on.
