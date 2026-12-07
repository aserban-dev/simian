---
title: 'UserSession with Google sign-in, the account sheet and resume of the gated action'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '28f6c10d80c16a76dc85bcc878b70e0053cc45be'
review_loop_iteration: 3
followup_review_recommended: true
context:
  - '{project-root}/mobile/CLAUDE.md'
warnings: ['oversized']
deferred:
  - summary: >-
      Android has no Google Services Gradle plugin, so Firebase.initializeApp() without options cannot read google-services.json once the owner adds it.
    evidence: |-
      mobile/android/app/build.gradle.kts and settings.gradle.kts do not apply com.google.gms.google-services, and there is no firebase_options.dart. Today this fails closed (the app stays guest, C-8) and auth.* is off in every build until the firebase row is Approved. The owner's native Firebase setup (out of scope here: "no change to the native Firebase config files") must add the plugin with the config files.
    location: >-
      mobile/lib/core/integrations/firebase_core/firebase_core_adapter.dart
    severity: medium
  - summary: >-
      iOS Info.plist has no reversed-client-ID URL scheme or GIDClientID for Google Sign-In.
    evidence: |-
      Without them the native GoogleSignIn SDK raises an uncatchable exception on authenticate(). Not reachable in this story: on iOS Google is listed only when Apple is also available (AC-5) and the Apple adapter is story 4-7, which must add these keys with the GoogleService-Info.plist.
    location: >-
      mobile/ios/Runner/Info.plist
    severity: medium
  - summary: >-
      The account sheet opens on the shell branch navigator, so the tab bar stays usable while it is open.
    evidence: |-
      showModalBottomSheet uses useRootNavigator false by default. Switching tabs leaves the sheet open on the old branch and requireAccount waiting. The fix (useRootNavigator true) needs a pop that reaches the root navigator; Navigator.of/pop is forbidden by test/scaffold_structure_test.dart (go_router owns navigation), and context.pop pops the shell's current navigator. Needs a small decision on how pageless root modals close under go_router.
    location: >-
      mobile/lib/features/onboarding_prompt/ui/account_sheet.dart:15
    severity: medium
  - summary: >-
      A restored Firebase session is guest until firebaseReadyProvider resolves, so a bearer call in that window goes out without a token.
    evidence: |-
      authBackendProvider is null while Firebase starts; UserSession is guest and idToken returns null, and the interceptor does not retry when the forced refresh is null. No bearer caller runs at launch yet (story 4-8 adds GET /me). Settle by a test that restores a signed-in backend and fires a bearer call before Firebase is ready.
    location: >-
      mobile/lib/core/integrations/auth/firebase_auth_backend.dart:40
    severity: medium (unverified)
  - summary: >-
      A sign-in that fails after the sheet was dragged down gives no feedback.
    evidence: |-
      The inline error belonged to the closed sheet; showAccountSheet awaits the pending sign-in and runs nothing on failure, but shows no snackbar. Accepted gap for now (review r3 CR-5); a snackbar with the signInFailed copy on the opener's context would close it.
    location: >-
      mobile/lib/features/onboarding_prompt/ui/account_sheet.dart:32
    severity: medium
  - summary: >-
      The provider buttons are plain FilledButtons, not Google-branded buttons as DESIGN.md (Account sheet) requires.
    evidence: |-
      DESIGN.md asks for provider buttons in platform-mandated styles, Google per its branding guidelines. Must land (official mark, colours, copy) before the owner turns auth.enabled on, for store review and Google's branding terms (review r3 CR-7).
    location: >-
      mobile/lib/features/onboarding_prompt/ui/account_sheet.dart:162
    severity: medium
  - summary: >-
      The provider-neutral auth providers live in the Firebase adapter file, so core/auth imports a file named after one vendor.
    evidence: |-
      authBackendProvider, signInAdapterFactoriesProvider, signInAdaptersProvider and targetPlatformProvider sit in core/integrations/auth/firebase_auth_backend.dart (review r3 CL-1, C-5; structural only, the SDK symbols stay confined). Move them to a vendor-neutral file when story 4-6 or 4-7 adds the next adapter.
    location: >-
      mobile/lib/core/integrations/auth/firebase_auth_backend.dart:44
    severity: low
  - summary: >-
      The story sources omit hosts the Firebase and Google Sign-In SDKs can reach once enabled.
    evidence: |-
      oauth2.googleapis.com and www.googleapis.com (Google Sign-In on iOS, both Approved) and firebaseinstallations.googleapis.com (Not checked) are not in the story's sources (review r3 SEC-1, SEC-2). None is reachable in this build: firebase_core stays off until the firebase row is Approved. Before approving that row the owner should record a dev build's traffic and add a register row for every host it shows.
    location: >-
      the source register (owner)
    severity: medium
  - summary: >-
      expire() does not sign out of Google, so the next sign-in may reuse the same Google account without asking.
    evidence: |-
      No data is kept or leaked (review r3 SEC-3). Story 4-8, which adds sign-out, should also call GoogleSignIn.signOut() through the adapter.
    location: >-
      mobile/lib/core/auth/user_session.dart:81
    severity: low
---

<intent-contract>

## Intent

**Problem:** A guest has no way to get an account: no session, no sign-in surface, no bearer token on non-public calls, and the guest Basket and Orders tabs are placeholders without the FR-44 "Create an account" action.

**Approach:** Add `UserSession` (the only code that signs in or clears the `user` scope) over an `AuthBackend` port and gated `SignInMethodAdapter`s (Google through Firebase Auth); an account sheet in `features/onboarding_prompt` opened by `requireAccount(...)` for the FR-2 actions and the guest empty states, which runs the pending action after success; and a Dio interceptor that sends the Firebase ID token only on `bearerAuth` operations and clears the user scope on a 401 `unauthenticated` that persists after one forced refresh.

## Boundaries & Constraints

**Always:**
- Sign-in methods appear only when `IntegrationGate.keyOn('auth.enabled')` and `keyOn('auth.providers.<method>')` hold and the adapter exists. On iOS, Google and Facebook appear only when Apple is also available; Apple is listed first on iOS and never on Android.
- `Firebase.initializeApp` is called only in `core/integrations/firebase_core/`, and only when `gate.enabled(Adapter.firebaseCore)`. `FirebaseAuth`/`GoogleSignIn` symbols appear only in `core/integrations/{auth,auth_google}/`. A lint test checks both.
- `AppDatabase.clearScope(StoreScope.user)` is called only from `core/auth/user_session.dart` (a lint test checks).
- With `auth.enabled` off the app runs as a guest: no Firebase call, no token, `user` scope kept.
- Public operations (no `bearerAuth` in the generated request's `extra['secure']`) never carry `Authorization`.
- Every string through ARB (en + es); every button has a semantic label (C-M4). Tokens never logged or stored by app code (C-9).
- Tests use fakes for `AuthBackend` and adapters; no platform channel or network (T-3).

**Never:**
- No Facebook or Apple adapter (stories 4-6, 4-7), no sign-out UI or preference carry-over (4-8), no App Check (4-9), no basket/wishlist/review features (later epics): only the gate mechanism and the guest tab empty states.
- No change to `docs/source-register.md`, `contract/client-integrations.yaml`, `config/*.json` or the native Firebase config files.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Gated action, guest | `requireAccount(GatedAction.addToBasket, run)` | Sheet opens with "Create a free account to fill your basket", providers, footer; `run` not called | — |
| Success | Tap Google, adapter returns success | Sheet closes, session `signedIn`, `run` called once, same route | — |
| Cancel in provider | adapter returns cancelled | Sheet stays, no message | — |
| Provider failure | adapter returns failed or throws | Sheet stays, inline "Couldn't sign in with Google…" | Retry allowed |
| Dismiss (no sign-in in flight) | swipe down / close | Sheet closes, `run` not called, route unchanged | — |
| Dismiss while a sign-in runs | drag down during sign-in | Sheet closes; `run` is called once if that sign-in succeeds, never on cancel or failure | — |
| Signed in already | session `signedIn` | `run` called, no sheet | — |
| No methods available | auth off or none approved | Sheet opens with reason and "Sign-in isn't available right now" line, no buttons | — |
| Bearer call | `getMe`, signed in | `Authorization: Bearer <token>` | — |
| Persisting 401 | 401 `unauthenticated`, refresh, retry 401 `unauthenticated` | one forced refresh, one retry, then backend sign-out + `user` scope cleared, session `guest`, error rethrown | — |
| Transient 401 | first 401, retry 200 | retry response returned, nothing cleared | — |
| `integrity_required` | 401 `integrity_required` | passed through, nothing cleared | — |

</intent-contract>

## Code Map

- `mobile/lib/core/integrations/integration_gate.dart` -- `Adapter` enum, `IntegrationGate.keyOn/enabled`, `integrationGateProvider` (reuse; read-only).
- `mobile/lib/core/integrations/approvals.g.dart` -- generated; the `firebase` row (firebaseinstallations) is `Not checked`, so `auth.*` keys are off in every build until the owner approves it.
- `mobile/lib/features/tip/data/tip_purchase_listener.dart:138` -- pattern for watching the gate and failing closed when an SDK cannot start (C-8).
- `mobile/lib/core/api/simian_client.dart` -- `dioProvider`, `defaultApiProvider` installs interceptors once; add the auth interceptor the same way.
- `mobile/packages/simian_api/lib/src/api/default_api.dart:74` -- generated requests put `{'type':'http','scheme':'bearer','name':'bearerAuth'}` in `extra['secure']`.
- `mobile/lib/core/store/app_database.dart:68` -- `clearScope(StoreScope.user)`; `appDatabaseProvider`.
- `mobile/lib/core/errors/error_mapper.dart` -- `appErrorCodeOf` reads the problem `code`; reuse to detect `unauthenticated`.
- `mobile/lib/core/ui/states/empty_state.dart` -- `EmptyState(kind: guestBasket|guestOrders)` with "Create an account" action.
- `mobile/lib/core/router/app_router.dart` -- Basket/Orders branches build `PlaceholderTab`; swap in the guest gate.
- `mobile/test/features/browse_fakes.dart` -- `FakeApiAdapter`, `fakeOverrides`, `memoryDatabase` for widget tests.
- Google Sign-In 7.2.0 API: `GoogleSignIn.instance.initialize()`, `authenticate()` → `GoogleSignInAccount.authentication.idToken`; cancel is `GoogleSignInException(code: GoogleSignInExceptionCode.canceled)`.

## Tasks & Acceptance

**Execution:**
- `mobile/pubspec.yaml` -- add `firebase_core`, `firebase_auth`, `google_sign_in` -- the SDKs of the approved rows.
- `mobile/lib/core/auth/sign_in_method.dart` -- `SignInMethod {apple, google, facebook}` with its `/config` key; `SignInOutcome {success, cancelled, failed}`; `SignInMethodAdapter` interface; `AuthBackend` port (`signedIn` stream, `idToken(forceRefresh)`, `signOut()`).
- `mobile/lib/core/integrations/firebase_core/firebase_core_adapter.dart` -- `firebaseReadyProvider`: `Firebase.initializeApp()` once when the gate enables `firebaseCore`; failure → false.
- `mobile/lib/core/integrations/auth/firebase_auth_backend.dart` -- `AuthBackend` over `FirebaseAuth`; `authBackendProvider` (null unless `auth.enabled` and Firebase ready); `signInAdaptersProvider` built from gated factories, platform rules and order; `targetPlatformProvider`.
- `mobile/lib/core/integrations/auth_google/google_sign_in_adapter.dart` -- Google → Firebase credential; maps cancel/failure.
- `mobile/lib/core/auth/user_session.dart` -- `UserSession` notifier (`SessionStatus.guest|signedIn`), `signIn(method)`, `idToken`, `expire()`; `availableSignInMethodsProvider`.
- `mobile/lib/core/auth/auth_interceptor.dart` -- bearer on `bearerAuth` ops; one forced refresh + retry; persisting 401 `unauthenticated` → `expire()`. Installed by `defaultApiProvider`.
- `mobile/lib/features/onboarding_prompt/{domain/gated_action.dart,ui/account_sheet.dart,ui/require_account.dart,ui/guest_tab.dart}` -- `GatedAction` reasons, the sheet, `requireAccount`, the guest Basket/Orders gate.
- `mobile/lib/core/router/app_router.dart` -- Basket/Orders use `GuestTabGate`.
- `mobile/lib/core/l10n/app_en.arb`, `app_es.arb` -- reason lines, footer, provider labels, failure and unavailable copy; regenerate.
- `mobile/test/core/auth/*`, `mobile/test/features/onboarding_prompt/*` -- tests named with AC ids, covering the matrix and the lints.

**Acceptance Criteria:**
- AC-1: Given a guest, when any of the six FR-2 `GatedAction`s is required, then the sheet opens and the action does not run; and no other screen of the app opens it (only `requireAccount` shows it; a lint checks callers).
- AC-2: Given the sheet, then it shows the action's reason line, the enabled providers and "New here or coming back? It's the same step."; when dismissed, nothing changes.
- AC-3: Given Google enabled, when sign-in succeeds the session is `signedIn`; a failure shows the inline message, a cancel shows none; a disabled or unapproved provider is absent.
- AC-4: Given success, then the pending action runs once on the same route; and "Create an account" on the guest Basket/Orders tab signs in and leaves the user on that tab with the guest state gone.
- AC-5: Given iOS, then Google is listed only when Apple is also available.
- AC-6: Given a signed-in session, then `bearerAuth` calls carry `Authorization: Bearer`; a 401 `unauthenticated` persisting after one forced refresh clears the `user` scope and returns to guest; lints show only `UserSession` signs in or clears.

## Spec Change Log

- 2026-12-07, round 3 (kept in round 4, review r3 CR-4): AC-2 "when dismissed, nothing changes" applies to a dismiss with no sign-in in flight. A drag-down during a running sign-in (which `PopScope` cannot stop) still runs the pending action once when that sign-in succeeds, because the user did sign in and FR-6 says the action resumes; a cancel or failure runs nothing. The I/O matrix Dismiss row is split accordingly. Known bad state avoided: an account created while the user's basket add silently vanished.
- 2026-12-07, round 4 (review r3 CR-1, C-8): every non-interactive Firebase or Google SDK call has its own timeout, mapped to the existing failure path: `idTokenTimeout` (15 s; `UserSession.idToken` gives `null`), `firebaseStartTimeout` (30 s; `firebaseReadyProvider` gives `false`), `googleStartTimeout` and `credentialExchangeTimeout` (30 s; `SignInOutcome.failed`). The interactive `GoogleSignIn.authenticate()` has none.
- 2026-12-07, round 4 (review r3 CR-2, T-5): the Google adapter runs `initialize()` once per `GoogleSignIn` instance (an `Expando`) instead of once per process through a static, so tests with their own fake are independent of order.

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 28 findings — high 0, medium 8, low 10, false 7, maybe-false 3
- findings:
  - `[medium]` `[defer]` (blind) No Google Services Gradle plugin on Android — owner's native Firebase setup; fails closed today (C-8); deferred.
  - `[medium]` `[defer]` (blind) iOS Info.plist lacks the Google Sign-In URL scheme — unreachable until the Apple adapter (AC-5, story 4-7); deferred.
  - `[medium]` `[patch]` (blind) Close/swipe/barrier still work during sign-in, so a later success drops the pending action — sheet wrapped in `PopScope(canPop: _busy == null)` and the close button disabled while busy; test "AC-4 the sheet cannot be dismissed while signing in" added.
  - `[medium]` `[defer]` (blind) Sheet opens on the branch navigator — `useRootNavigator: true` was tried but needs `Navigator.pop`, which `scaffold_structure_test.dart` forbids; deferred with the decision needed.
  - `[low]` `[reject]` (blind) Provider buttons lack brand styling — no brand assets or rules in the spec/UX; fix adds assets per provider.
  - `[low]` `[reject]` (blind) `expire()` does not sign out of Google — only affects account switching after a forced expiry; needs a new port method.
  - `[low]` `[reject]` (blind) No single-flight on concurrent 401s — `clearScope` and `signOut` are idempotent; fix adds shared-future state.
  - `[maybe-false]` `[defer]` (blind) Bearer calls in the start-up window carry no token — would be medium; settle with a restored-session test once a launch-time bearer caller exists (4-8); deferred.
  - `[medium]` `[patch]` (blind) Backend-driven user-scope clear untested — test "AC-6 a backend sign-out clears only the user scope" added.
  - `[low]` `[defer]` (blind) Google adapter untested beyond `googleOutcomeOf` — needs SDK fakes; recorded in deferred.
  - `[false]` `[reject]` (blind) Reporting a review gets the review reason line — AC-1 defines six FR-2 actions; report shares `writeReview` by design.
  - `[low]` `[patch]` (blind) `_guestGate` wildcard sends any tab to the Basket gate — now matches `AppTab.basket` explicitly, other tabs get `PlaceholderTab`.
  - `[false]` `[reject]` (blind) Guest-tab button leads to "unavailable" while auth is off — the matrix row "No methods available" specifies exactly this.
  - `[low]` `[reject]` (blind) Lint comment stripping is loose — false negatives need contrived one-line code; fix adds a tokenizer.
  - `[false]` `[reject]` (edge) `onRequest` hangs when `idToken` throws — `UserSession.idToken` catches every backend error and returns null.
  - `[maybe-false]` `[reject]` (edge) `onError` hangs when refresh/expire throws non-Dio — `idToken` and `expire` catch everything; `fetch` throws `DioException`; would be low.
  - `[false]` `[reject]` (edge) A null forced refresh never expires the session — deliberate: a transient refresh failure must not wipe data; a revoked session is cleared by the backend-stream listener (now tested).
  - `[false]` `[reject]` (edge) Retry of FormData/stream bodies — no `bearerAuth` operation sends one.
  - `[low]` `[reject]` (edge) Concurrent persisting 401s expire several times — same as the single-flight row; idempotent.
  - `[medium]` `[patch]` (edge) Dismiss during sign-in drops the action — same fix as the blind row.
  - `[low]` `[reject]` (edge) `requireAccount` skips `run` when the caller unmounts on sign-in — FR-2 callers' screens stay mounted; the guest tabs' `run` is a no-op.
  - `[maybe-false]` `[defer]` (edge) Restored user sees guest state until Firebase is ready — same as the start-up row; deferred.
  - `[low]` `[patch]` (edge) Router wildcard — same fix as the blind row.
  - `[low]` `[reject]` (edge) Google stays signed in at SDK level when the Firebase exchange fails — the app stays guest; the next tap re-authenticates.
  - `[false]` `[reject]` (edge, claim) Persisting-401 claim fails when the refresh yields null — the spec's persisting row has a successful refresh; see the null-refresh row.
  - `[medium]` `[patch]` (verification-gap) Listener-driven user-scope clear never asserted — same test as the blind row.
  - `[medium]` `[patch]` (verification-gap) `auth.enabled` gate in `authBackendProvider` unobservable — added `authBackendFactoryProvider`; tests "auth.enabled off keeps no backend although Firebase runs for push and Google is on" and "auth.enabled on with Firebase ready builds the backend".
  - `[false]` `[reject]` (verification-gap, other) Null refresh leaves the session signed in — same refutation as the edge row.
  - Intent alignment: no divergence reported (R1a, R2a, R3a, R4b implemented; the iOS rule shows no methods until story 4-7, as AC-5 requires).

## Design Notes

The sheet returns `true` only after `UserSession.signIn` succeeds; `requireAccount` then calls the pending action with the caller's own context, so the user stays on the same screen (FR-6). The guest Orders empty state reuses a new reason line "Create a free account to see your orders" (no UX copy exists for it). Firebase options come from the native per-flavor config files the owner adds (`google-services.json`, `GoogleService-Info.plist`); without them `initializeApp` fails and the app stays guest (C-8).

## Verification

**Commands:**
- `cd mobile && dart format --output=none --set-exit-if-changed lib test tool` -- no changes
- `cd mobile && flutter analyze` -- no issues
- `cd mobile && flutter test` -- all pass

## Auto Run Result

Status: done

**Summary.** `UserSession` (guest | signedIn) over an `AuthBackend` port, with gated sign-in adapters (Google through Firebase Auth, built only when `auth.enabled` and `auth.providers.google` are on for approved rows and Firebase started); the account sheet in `features/onboarding_prompt`, opened only by `requireAccount(...)` for the six FR-2 actions and the guest Basket/Orders tabs, which runs the pending action once after a successful sign-in; and `AuthInterceptor`, which sends the ID token only on `bearerAuth` operations and expires the session (backend sign-out + `user` scope clear) on a 401 `unauthenticated` that persists after one forced refresh. Round 2 re-applied round 1's discarded work (it timed out in review), verified it and ran the review. Round 2 also timed out (3600 s) before committing; round 3 re-applied its discarded patch unchanged, re-verified and committed it first.

**Files changed.**
- `mobile/pubspec.yaml`, `pubspec.lock` — `firebase_core`, `firebase_auth`, `google_sign_in`.
- `mobile/lib/core/auth/sign_in_method.dart` — `SignInMethod`, `SignInOutcome`, adapter and `AuthBackend` ports, platform order rules.
- `mobile/lib/core/auth/user_session.dart` — the session notifier; the only `clearScope(StoreScope.user)` caller.
- `mobile/lib/core/auth/auth_interceptor.dart` — bearer header, one forced refresh and retry, expiry.
- `mobile/lib/core/api/simian_client.dart` — installs the interceptor.
- `mobile/lib/core/integrations/firebase_core/firebase_core_adapter.dart` — gated, once-only `Firebase.initializeApp`.
- `mobile/lib/core/integrations/auth/firebase_auth_backend.dart` — Firebase `AuthBackend`, `authBackendFactoryProvider`, `authBackendProvider`, `signInAdaptersProvider`.
- `mobile/lib/core/integrations/auth_google/google_sign_in_adapter.dart` — Google → Firebase credential.
- `mobile/lib/features/onboarding_prompt/{domain/gated_action.dart, ui/account_sheet.dart, ui/require_account.dart, ui/guest_tab.dart}` — reasons, sheet, gate, guest tabs.
- `mobile/lib/core/router/app_router.dart` — Basket/Orders use `GuestTabGate`.
- `mobile/lib/core/l10n/app_en.arb`, `app_es.arb` (+ generated) — sheet copy.
- `mobile/test/core/auth/*`, `mobile/test/features/onboarding_prompt/account_sheet_test.dart`, `mobile/test/core/ui/adaptive/adaptive_widgets_test.dart` — tests and lints.

**Review findings.** 28 findings: 4 patch entries (3 medium, 1 low: no dismiss while signing in; backend-sign-out clear test; `auth.enabled` gate made testable and tested; router wildcard), 4 deferred (Android Gradle plugin, iOS Google URL scheme, sheet on the branch navigator, start-up token window (unverified)); the Google adapter tests item was closed in round 3 (see QA). The rest rejected with reasons in the triage log.

**Follow-up review: recommended** (3 medium patched).

**QA (round 3, Eufrosina).** The drag-down risk was real: a fling of the sheet during sign-in closes it through `Navigator.pop`, which skips `PopScope`, and the pending action was dropped (AC-4). Fix: `AccountSheet.onSignInStarted` hands each sign-in to `showAccountSheet`, which, when the sheet closes without `true`, waits for the last sign-in and reports its success, so a success after any dismiss still runs the action once; a cancel or failure still runs nothing. Tests added: `account_sheet_test.dart` "AC-4 a drag down while signing in still runs the action once after success", "AC-2 a drag down while signing in, then a cancel, runs nothing", "AC-2 a dismiss after a failed attempt runs nothing"; `test/core/integrations/auth_google/google_sign_in_adapter_test.dart` (AC-3: credential exchange with the Google ID token, cancel and other Google errors, no ID token, failed Firebase exchange, failed `initialize()` retried on the next tap, one start per process), which closes the deferred "Google adapter untested" item.

**Verification.** `dart format --set-exit-if-changed lib test tool`: 0 changed. `flutter analyze`: no issues. `flutter test`: 505 passed, 0 failed (full suite about 11.5 min on this host; the story's own tests are 71, about 2 min).

**Residual risks.** Nothing has run on a device; auth stays off in every build until the owner approves the `firebase`, `firebase_auth` and `google_sign_in` rows and adds the native Firebase setup (see deferred). Docs for the learn step: `mobile/CLAUDE.md` should describe `core/auth/`, `features/onboarding_prompt/`, the auth integrations and that Basket/Orders are now guest gates.

**Round 4 (review r3 fixes).**
- CR-1 (C-8): timeouts on `getIdToken` (through `UserSession.idToken`), `Firebase.initializeApp`, `GoogleSignIn.initialize` and `signInWithCredential`, each mapped to the existing failure path. Tests under `fakeAsync` with never-completing fakes: "AC-6 a token read that hangs gives no token after idTokenTimeout", "AC-6 a Firebase start that hangs fails closed after firebaseStartTimeout", "AC-3 a Google start that hangs fails after googleStartTimeout", "AC-3 a Firebase exchange that hangs fails after credentialExchangeTimeout". `fake_async` (already locked at 1.3.3 as a transitive dependency) is now a direct dev dependency.
- CR-2 (T-5): per-instance Google start (`Expando`); the adapter tests no longer depend on order (also run with `--test-randomize-ordering-seed`), and "starts once" uses two adapters over the same instance in one test.
- CR-3: interceptor tests for a retry that fails with 500 or 401 `integrity_required` (session kept), and a forced refresh that gives no token or throws (no retry, nothing cleared).
- CR-4: recorded in the Spec Change Log; Dismiss row split. CR-5, CR-7, CL-1, SEC-1/SEC-2, SEC-3: deferred (front matter). CL-4 stays deferred (branch navigator).
- CR-6, CL-2: every lint pattern is named and checked against a planted line (matches, and does not match when commented out); the account-sheet lint matches `showAccountSheet` and `AccountSheet` as words, so tear-offs are caught; a `//` inside a string such as `https://` no longer hides the rest of a line.
- CR-8: `fr2GatedActions` moved into the test. CR-9: the failure icon is wrapped in `ExcludeSemantics`. CR-10: this section and the front matter. CL-3: the untagged tests now carry AC ids.
- Verification: `dart format --set-exit-if-changed lib test tool` 0 changed; `flutter analyze` no issues; `flutter test` 524 passed, 0 failed.
