# Epic 4 Context: Accounts: sign in only when needed

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A guest browses freely and is asked to sign in only when attempting a gated action. They sign in with Apple (iOS only), Google or Facebook through Firebase Auth, land back where they were, and the pending action completes. The backend knows users only through Firebase ID tokens and creates accounts lazily, with no registration form.

## Stories

- Story 4.1: Contract for /me and auth problem codes
- Story 4.2: AuthUser extractor with JWKS, deletion-marker check and single-row provisioning
- Story 4.3: Server verification of X-Firebase-AppCheck on non-public routes
- Story 4.4: In-process token buckets per user with 429 rate_limited
- Story 4.5: UserSession with Google sign-in, the account sheet and resume of the gated action
- Story 4.6: Facebook Login adapter with minimal SDK data
- Story 4.7: Native Sign in with Apple on iOS through Firebase
- Story 4.8: Sign out to guest mode, and device preferences copied to new profiles
- Story 4.9: Firebase App Check on the client with App Attest and Play Integrity

## Requirements & Constraints

- Only gated actions open the account sheet. The sheet shows a reason line, the enabled providers and a "same step" footer, and dismissing it changes nothing. Public reads never require a token.
- A user row holds only the minimum personal data (no extra profile data). Every user-scoped query has a `user_id` predicate, and resources the user does not own return 404.
- Tokens, and any Apple codes or tokens, never reach logs.
- Apple sign-in is iOS-only, so the Android build has no Apple code path. On iOS, Google is offered only when Apple is also enabled.
- A disabled or unapproved provider is absent from the sheet. A device that cannot attest still browses as a guest.
- Sign-out confirms, clears the `user` scope, keeps the catalogue browsable offline, and unregisters the push token best effort. A new account inherits the guest's language and currency, and a returning user's profile values win.
- Rate limits: 120 requests/min with burst 30 per authenticated user, and 10/min for `POST /orders` and `POST …/reviews`. Config can only lower them.

## Technical Decisions

- Problem errors are problem+json `{type, title, status, code}`. `code` is a contract enum that includes `unauthenticated`, `integrity_required` and `rate_limited`. The client maps codes to localised strings, and the server sends no user-facing text.
- Identity: one axum `AuthUser` extractor verifies the RS256 Firebase ID token against cached JWKS. It checks `iss` = `https://securetoken.google.com/<project_id>`, `aud` = project id, non-empty `sub`, `exp` and `iat`, with the project id from per-environment config. It then computes an HMAC of the uid and, in one transaction holding `pg_advisory_xact_lock` on the marker, returns 401 if a deletion marker matches. Otherwise it runs `INSERT … ON CONFLICT DO NOTHING` and loads the user. `DELETE /me` takes the same lock.
- `DELETE /me` is one transaction. It cascades user rows, recomputes ratings, inserts the deletion marker and enqueues a `firebase_delete_user` job. Apple revocation happens on the device first, with up to 3 attempts, and never blocks deletion.
- Contract: `GET /me`, `PATCH /me` (language, currency, notifications) and `DELETE /me` (no body) use bearer and `X-Firebase-AppCheck` security schemes. There is no Apple endpoint. 401 distinguishes `unauthenticated` from `integrity_required`, and 429 carries `Retry-After`.
- App Check: an axum layer verifies `X-Firebase-AppCheck` on non-public routes. It checks RS256 against the Firebase App Check JWKS, `iss` = `https://firebaseappcheck.googleapis.com/<project_number>`, an `aud` array containing `projects/<project_number>`, and `sub` in the app-id list, all per environment. It enforces only while `integrity.enabled` is on. Single-use write tokens are deferred.
- Rate limiting uses an in-memory `governor` token bucket keyed by user id. Per-IP limits for public routes are at the Cloudflare edge only, not in the API.
- The client sends `Authorization: Bearer <Firebase ID token>` and `X-Firebase-AppCheck`. Only `UserSession` signs in. A persisting 401 `unauthenticated` after one forced token refresh clears the `user` scope. On 401 `integrity_required` the app refreshes the App Check token and retries once, clearing nothing. The App Check debug provider exists only in `dev` builds.
- Each mobile provider SDK sits behind a `/config` key (`auth.enabled`, `auth.providers.{google,facebook,apple}`, `integrity.enabled`) and an `Approved` source-register row. `auth.enabled` off runs the app as a guest with no Firebase Auth call.
- No SDK self-starts. `Firebase.initializeApp` runs only in the `firebase_core` adapter. The Facebook SDK is initialised only by `auth_facebook`, with auto app events and advertiser-ID collection off.
- The Dart client in `mobile/packages/simian_api/` is generated from `backend/openapi/simian.yaml` and never hand-edited. Contract changes are checked by the `contract_routes` test, and operations not yet implemented carry `x-simian-pending`.

## UX & Interaction Patterns

- The account sheet is the single sign-in surface, opened only by gated actions and by the guest basket/orders "Create an account" empty states, which land on that tab.
- After sign-in the pending action completes on the same screen. A failure shows an inline message and a cancel shows none.

## Cross-Story Dependencies

- 4.1 builds on the catalogue contract (1-3) and gates 4.7. 4.2 needs 4.1 and the outbound client (2-3). 4.3 needs 4.2 and the flags/config work (2-2). 4.4 needs 4.2.
- 4.5 needs 4.2, the mobile integration gate (2-6) and the error/empty states (3-7). 4.6, 4.7 and 4.8 build on 4.5, and 4.8 also needs the language and currency prefs (3-5). 4.9 needs 4.3 and 2-6.
- Sign-out (4.8) calls the push-token unregister endpoint from story 7-1, and is a no-op until that exists.
- The account deletion flow (AD-6) and the Apple revocation on the device are covered elsewhere. This epic supplies the contract, extractor and lock they rely on.
