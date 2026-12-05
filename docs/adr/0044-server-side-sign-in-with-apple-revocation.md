# 0044. Revoke Sign in with Apple tokens on the server, from a refresh token captured at sign-in, for iOS and Android

- **Status:** Superseded by [0046](0046-sign-in-with-apple-ios-only-revoked-on-device.md)
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4 (round 2, review finding SEC-6); supersedes the Apple part of ADR 0031
- **Rules touched:** FR-4.AC-2, FR-10.AC-7, FR-10.AC-10, NFR-P1, S-1, S-9, C-9

## Context

FR-10.AC-7 requires that deletion revokes the Sign in with Apple token for every Apple user, retried on failure, without blocking deletion. Apple sign-in is offered on Android too (FR-4.AC-2). FlutterFire's `revokeTokenWithAuthorizationCode` is Apple-platform-only, and the round-1 design gave up after 3 client attempts. Apple's `POST https://appleid.apple.com/auth/revoke` needs a token (refresh or access token) and a `client_secret` JWT signed with the team's Sign in with Apple key. A refresh token comes from `POST /auth/token` with a single-use authorization code that expires after 5 minutes. Spine AD-6, AD-20.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Client-side FlutterFire revocation at deletion (round 1) | No server credential | iOS only; bounded attempts; nothing to retry once the app is gone |
| B. Client gets a fresh authorization code at deletion and sends it with `DELETE /me`; server exchanges it at once and queues revocation | No stored Apple token | If Apple is down during the request, the 5-minute code is lost and revocation never happens |
| C. Client sends the authorization code right after each Apple sign-in; server exchanges it and stores the refresh token encrypted; deletion queues a revocation job retried until success | Same path on both platforms; deletion needs no Apple round-trip; retries are unbounded | Stores one Apple refresh token per Apple user (a credential, added to NFR-P1) |

## Decision

Option C, with B as the fallback when no token is stored.

1. **One sign-in path on both platforms.** The app uses the `sign_in_with_apple` package on iOS (native) and Android (web flow), then signs in to Firebase with the Apple `idToken` and raw nonce. The Android web flow returns through `POST /auth/apple/callback`, a public, unauthenticated API endpoint. It accepts only Apple's `form_post` and answers 303 to the app's intent URL with the received parameters. It stores nothing and logs nothing beyond C-9 fields.
2. **Capture.** After each Apple sign-in the app calls `POST /me/apple-authorization {authorization_code}` (authenticated, App Check gated). The server exchanges the code at `appleid.apple.com/auth/token` through the outbound client (`System::AppleId`), and stores only the refresh token, encrypted with AES-256-GCM under `apple_token_key` from Key Vault, in `apple_tokens(user_id PK → users ON DELETE CASCADE, refresh_token_enc, created_at)`. A failed exchange returns 503 `unavailable`; the app retries it on the next launch while `GET /me` reports `apple_token_missing: true`.
3. **Revocation job.** `DELETE /me`, in its transaction, reads and decrypts the stored token and inserts an `apple_revoke` job with no `user_id`. The payload holds the token, encrypted under the same key. The cascade then removes `apple_tokens`. The job revokes with `token_type_hint=refresh_token`. It is at-least-once and retried with backoff until it succeeds (ADR 0032); Apple answers 200 for a token already revoked, so a repeat is harmless. The row is deleted on success. A job still pending after 24 h logs `apple_revoke_overdue` (alert to the owner), like `firebase_deletion_overdue`.
4. **Fallback.** If an Apple user has no stored token, the deletion confirmation re-authenticates with Apple through the same package and sends the fresh code in the `DELETE /me` body. The server exchanges it before the transaction (one call, 10 s timeout) and queues the job with the resulting token. If that exchange fails, the transaction instead queues an `apple_exchange_revoke` job whose payload is the code, encrypted like a token. The job retries the exchange with backoff (respecting the outbound client's hold) until it succeeds, then revokes as in item 3, or until the code's 5-minute lifetime ends. Only then is `apple_revoke_unavailable` logged, which alerts the owner. Without a token the manual runbook cannot revoke one user's grant: it records the case for the owner, who may ask Apple developer support, or revoke the Sign in with Apple key, which invalidates every token issued with it. Deletion is never blocked (FR-10.AC-7). (Amended round 3, SEC-11.)
5. **Key versions (round 3, SEC-14).** Every encrypted value (`apple_tokens.refresh_token_enc` and job payloads) is stored as `key_id || nonce || ciphertext`, where `key_id` names the Key Vault key version, and decryption picks the key by `key_id`. Rotating `apple_token_key` (FR-67.AC-5) adds the new version, runs `simian-seed apple-tokens reencrypt` (rewrites every value under the new version in batches; idempotent), checks that no value still names the old version, and only then disables the old version.
6. The `client_secret` JWT (ES256, 5-minute lifetime) is minted per call from the `.p8` key in Key Vault. The Apple key id, team id and the iOS and Android (Services ID) client ids are per-environment config.

## Consequences

- New endpoints in the contract: `POST /auth/apple/callback`, `POST /me/apple-authorization`, a job kind `apple_exchange_revoke` (at least once, until success or code expiry), and an optional `apple_authorization_code` in the `DELETE /me` body.
- New flags: `systems.apple_id.enabled` (server) and `auth.providers.apple` (client, already present). With the server switch off, capture returns 503 and revocation jobs wait as pending.
- The FlutterFire `revokeTokenWithAuthorizationCode` call is removed from the app.

## Compliance

S-1: `appleid.apple.com` needs an `Approved` register row before any of this runs (ADR 0043). NFR-P1 / S-9: the Apple refresh token is new server-side personal data: a credential, encrypted at rest, deleted with the account, and kept after deletion only in the pending `apple_revoke` job. This is recorded as an assumption for Onofrei (PM) to add to NFR-P1 and for Veronel (Security & Compliance) to check. Tokens and codes are never logged (C-9).
