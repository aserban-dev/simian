# 0046. Offer Sign in with Apple on iOS only, and revoke it on the device through Firebase

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** the owner; recorded by Claude Code at the owner's request
- **Stage / story:** owner correction after stage 5, before the planning PR merged; supersedes [0044](0044-server-side-sign-in-with-apple-revocation.md)
- **Rules touched:** FR-4.AC-1, FR-4.AC-2, FR-10.AC-7, NFR-P1, S-1, S-9

## Context

The spec (§3.4) required Sign in with Apple because App Store guideline 4.8 asks for it on iOS when other social logins are offered. The PRD assumed Apple on Android too (FR-4.AC-2, `[ASSUMPTION]`), which led ADR 0044 to a server-side design: an Apple web flow on Android, a callback endpoint, refresh tokens captured at sign-in and stored encrypted, and revocation jobs. The owner decided that Apple is for iOS only, and that the ID token the backend trusts is the one Firebase issues.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Apple on iOS only; on-device revocation through FlutterFire `revokeTokenWithAuthorizationCode` at deletion | No Apple token, key or endpoint on the server; one native flow; meets guideline 5.1.1(v) on iOS | Revocation is attempted only while the app is open (up to 3 attempts) |
| B. Apple on both platforms with server-side revocation (ADR 0044) | Server retries until success | Stores Apple refresh tokens (new personal data and a credential), adds a web flow, a callback, two endpoints, two job kinds, a Key Vault key and an Apple `System` variant |

## Decision

Option A, by owner decision. Android offers Google and Facebook only. At the deletion confirmation an Apple user re-authenticates with Apple natively, and the app calls `revokeTokenWithAuthorizationCode` with the fresh code, up to 3 attempts, then always calls `DELETE /me`. Revocation never blocks deletion.

## Consequences

- Removed from the design: `POST /auth/apple/callback`, `POST /me/apple-authorization`, the Apple code in the `DELETE /me` body, the `apple_tokens` table, the `apple_revoke` and `apple_exchange_revoke` job kinds, the `apple_revoke_overdue` and `apple_revoke_unavailable` alerts, the `apple_token_key` and the `.p8` key in Key Vault, `simian-seed apple-tokens reencrypt`, and the backend `System::AppleId` variant with its `systems.apple_id.enabled` flag.
- Kept: the mobile `auth_apple` adapter and its `auth.providers.apple` key, gated by the register (ADR 0045), on iOS only.
- Owner setup: the Sign in with Apple key (Services ID, team ID, key ID, private key) is entered in the Firebase console's Apple provider, which Firebase needs to revoke tokens; it is never stored in Key Vault or read by the backend.
- Spine AD-6, AD-7, AD-16 and AD-20, ADR 0031, 0032, 0040, 0041 and 0043, the PRD and the epics are updated to match. Stories `4-7-apple-sign-in` and `9-2-apple-revocation` keep their keys and are rescoped to iOS-native sign-in and on-device revocation.

## Compliance

S-1: the backend contacts no Apple endpoint; the device contacts `appleid.apple.com` only through the `auth_apple` adapter, which needs an `Approved` register row (ADR 0045). S-9 / NFR-P1: no Apple token or code is stored on the server, so no new server-side personal data. Guideline 5.1.1(v) is met on iOS, the only platform that offers Sign in with Apple.
