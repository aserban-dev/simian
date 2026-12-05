# 0038. Use Firebase App Check (App Attest, Play Integrity) for app integrity on non-public endpoints only

- **Status:** Proposed (needs the owner to approve a source-register row for Firebase App Check)
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** S-1, S-8, FR-54 (OQ-3), NFR-S5, FR-65.AC-2

## Context

FR-54.AC-4 leaves to stage 4: App Attest and Play Integrity directly or through Firebase App Check, the token lifetime, single-use tokens for writes, and rooted or jailbroken behaviour. OQ-3 asks whether public reads are gated. Spine AD-13.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Direct App Attest + Play Integrity, with our own verification and token minting | No extra vendor | Two attestation protocols, Apple and Google server calls, our own token issuer, and a debug path to build |
| B. Firebase App Check with both providers | One Flutter plugin; Firebase mints a short-lived JWT the backend verifies offline against JWKS; debug provider for emulators | One more external system (Firebase is already used) |

## Decision

Option B. The token TTL is 1 h (FR-54.AC-1: obtained once per session, refreshed by the SDK). The API verifies `X-Firebase-AppCheck` on every non-public endpoint (RS256 against `https://firebaseappcheck.googleapis.com/v1/jwks`, issuer `https://firebaseappcheck.googleapis.com/<project-number>`, an `aud` array containing `projects/<project-number>`, and `sub` in the configured app-id list, all per environment). Invalid or missing tokens get 401 `integrity_required`, and the client refreshes and retries once (FR-54.AC-3). Public reads are not gated (OQ-3 default). A device that fails attestation, including a rooted or jailbroken one that fails Play Integrity's device verdict, can browse as a guest but cannot call account endpoints. The debug provider is compiled only into `dev` builds. Single-use tokens for writes are deferred to v2 (NFR-S5 accepted risk).

## Consequences

- Draft register row for the owner (Veronel (Security & Compliance) to check): `Firebase App Check | firebaseappcheck.googleapis.com | Proposed | App integrity tokens (FR-54) | Firebase terms | Firebase project per env | None (device attestation) | To check | — | Kill switches: integrity.enabled, systems.appcheck_jwks.enabled`.
- The flag `integrity.enabled` (ADR 0040) lets the owner turn App Check off during a provider outage. It is served by `GET /config`, so in one change the app stops calling App Check and the server stops enforcing it.

## Compliance

No personal data is sent. S-8: the client and server switch is `integrity.enabled` in `flags`. The source-register row must be `Approved` before the integrity story ships.
