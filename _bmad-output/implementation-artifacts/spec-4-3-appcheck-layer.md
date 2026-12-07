---
title: 'Server verification of X-Firebase-AppCheck on non-public routes'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '28f6c10d80c16a76dc85bcc878b70e0053cc45be'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/docs/standards/coding.md'
  - '{project-root}/docs/standards/testing.md'
warnings: []
deferred:
  - summary: >-
      The shared KeyCache holds a tokio Mutex across the JWKS fetch, so a slow key refresh queues every secured request behind it.
    evidence: |-
      KeyCache::key locks for cache hits too and awaits source.fetch() under the lock; OutboundClient may wait up to 60 s on a held system. The same code ran in FirebaseVerifier before story 4-3 moved it into KeyCache. Fix: fetch outside the lock or single-flight with a fast read path.
    location: >-
      backend/crates/integrations/src/firebase/mod.rs (KeyCache::key)
    severity: medium
  - summary: >-
      Docs and deployment config do not name SIMIAN_FIREBASE_PROJECT_NUMBER and SIMIAN_APPCHECK_APP_IDS.
    evidence: |-
      backend/CLAUDE.md, AGENTS.md and the terraform api_env have no entry for them, so a deploy runs App Check unconfigured (fails closed once integrity is enforced). These are bookkeeping files the learn step writes after the merge.
    location: >-
      backend/CLAUDE.md
    severity: low
  - summary: >-
      The production branch of build_integrity (no injected source, AppCheckKeySource over the outbound client) is never run by a test.
    evidence: |-
      tests/appcheck_startup.rs always injects a source; AppCheckKeySource is unit-tested alone. A slip that wires GoogleKeySource there would compile and pass every test, then refuse every real token once integrity is enforced. Settle with a way to inject a transport into the client prepare builds, or a test that reads which System the built source fetches. Same gap as build_auth in story 4-2.
    location: >-
      backend/crates/api/src/lib.rs (build_integrity)
    severity: medium
---

<intent-contract>

## Intent

**Problem:** Secured routes (`GET|PATCH /me`, and every later route with `bearerAuth` + `appCheck` security) accept requests from any client; the `X-Firebase-AppCheck` header is never checked (epics.md Story 4.3 AC-1..AC-3; AD-13, ADR 0038; FR-54.AC-2).

**Approach:** An `AppCheckVerifier` in `crates/integrations/src/appcheck/` checks the token (RS256 against the App Check JWKS fetched through `OutboundClient` as `System::AppcheckJwks`, then `iss`, `aud`, `sub`, `exp`). An axum route layer in `crates/api/src/integrity/` runs it on every route marked `secured` in `ROUTES`, and answers 401 `integrity_required` while integrity is enforced.

## Boundaries & Constraints

**Always:**
- Enforced = the effective `integrity.enabled` switch, exactly as `GET /config` serves it to the app (the `flags` value AND every register row mapped to `integrity.enabled` `Approved`). Client and server so agree on whether App Check is in force (ADR 0038 Consequences). Tests may override the "rows approved" part.
- Token rules (AD-13): header `alg` = `RS256` with a `kid`; signature valid for that key; `iss` = `https://firebaseappcheck.googleapis.com/<project_number>`; `aud` a JSON array containing `projects/<project_number>`; `sub` in the configured app-id list; integer `exp` > now. Any failure, a missing/blank header, or (while enforced) missing App Check config → 401 problem `{code: integrity_required}` matching the contract's `Unauthenticated` response, and the handler does not run.
- Keys only through `OutboundClient` (`System::AppcheckJwks`, URL `https://firebaseappcheck.googleapis.com/v1/jwks`, row `appcheck_jwks` Approved); cache honours `Cache-Control: max-age`, capped at 6 h (register row), floor 60 s; one refetch per unknown `kid`, at most once per 60 s (same rules as the Firebase key cache, shared code).
- Config only from `SIMIAN_FIREBASE_PROJECT_NUMBER` (ASCII digits) and `SIMIAN_APPCHECK_APP_IDS` (comma-separated, trimmed, blanks dropped). Both optional at startup; invalid number → `config_invalid`.
- Logs: only `event = "integrity_rejected"` with a stable `error_code`; never the token, app id or header.
- Public routes (`security: []` in the contract) never pass through the layer.
- Tests inject keys and clock; no network (T-2, T-3, T-5).

**Never:** single-use/replay-protected tokens (v2); client-side App Check (story 4-9); rate limits (4-4); contract changes; committed private keys; edits to bookkeeping files.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Valid token, enforced | good App Check token + good Bearer on `GET /me` | 200 `Me` | none |
| Missing / blank header, enforced | no `X-Firebase-AppCheck` | 401 `integrity_required` | handler not run |
| Bad signature / unknown kid / wrong alg | each | 401 `integrity_required` | — |
| Wrong iss / aud string or missing project / sub not listed / expired | each | 401 `integrity_required` | — |
| Enforced but not configured | number or app ids unset | 401 `integrity_required` | `error_code=appcheck_not_configured` |
| Flag off | `integrity.enabled=false`, no header | `GET /me` with Bearer → 200 | none |
| Rows not approved | flag on, rows not Approved | not enforced (as `/config` serves false) | none |
| Public route, enforced | `GET /products` etc. without header | never 401 | — |

</intent-contract>

## Code Map

- `backend/crates/integrations/src/firebase/mod.rs` -- `KeySource`, `KeySet`, `PublicKey`, `parse_jwks`, `parse_max_age`, cache logic in `FirebaseVerifier::key/refresh` (lines 235–278) and token split/signature in `verify` (170–206): extract `pub(crate) KeyCache` and `pub(crate) split_rs256`/`verify_rs256` so App Check reuses them unchanged; firebase tests must stay green.
- `backend/crates/integrations/src/firebase/testkit.rs` -- `TestKey::generate/sign/public`, `MemoryKeySource`: reuse for App Check tests.
- `backend/crates/integrations/src/http/policy.rs:57` -- `AppcheckJwks` already pinned to `firebaseappcheck.googleapis.com`.
- `backend/crates/api/src/lib.rs` -- `AppState`, `Route`, `ROUTES`, `app()`, `prepare_with`, `build_auth`; add `secured`, `integrity`, layer wiring, `build_integrity`.
- `backend/crates/api/src/config.rs` -- add the two `SIMIAN_*` variables.
- `backend/crates/api/src/config/client.rs` -- `APPROVED`, `ROWS_BY_KEY`; `simian_domain::flags::client_switches` gives the effective `integrity.enabled`.
- `backend/openapi/simian.yaml:921-939` -- `Unauthenticated` response with code `integrity_required` (already present).
- `backend/crates/api/tests/support/auth.rs` -- `state()`, `call()`, `assert_contract`; extend with an App Check header.

## Tasks & Acceptance

**Execution:**
- `backend/crates/integrations/src/firebase/mod.rs` -- extract shared `KeyCache` + RS256 split/verify -- one cache implementation (C-10).
- `backend/crates/integrations/src/appcheck/{mod,tests}.rs` (+ `lib.rs`) -- `AppCheckKeySource` (OutboundClient), `AppCheckVerifier::new(project_number, app_ids, source)`, `verify(token, now) -> Result<(), AppCheckError>`, `AppCheckError::code()`; unit tests per matrix token row, max-age cap.
- `backend/crates/api/src/integrity/mod.rs` -- `Integrity {verifier, rows_approved, clock}` (Default: unconfigured, rows from the embedded register), `enforced(&Flags)`, middleware `require`.
- `backend/crates/api/src/lib.rs`, `config.rs` -- `Route.secured`, layer on secured routes, `AppState.integrity`, `prepare_with_sources`, config fields; update every `AppState {..}` literal in tests.
- `backend/crates/api/tests/appcheck.rs` -- matrix rows through HTTP (no DB, in-memory accounts), contract validation of 401, `ROUTES.secured` equals contract security, log capture.

**Acceptance Criteria:**
- Given `ROUTES`, when compared with `openapi/simian.yaml`, then a route is `secured` exactly when its operation has non-empty `security`.
- Given the workspace, when `cargo fmt --check`, `clippy -D warnings` and `cargo test --workspace` run, then all pass.

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 25 findings — high 0, medium 5, low 11, false 7, maybe-false 2
- findings:
  - `[medium]` `[patch]` Blind: keys unavailable / appcheck_jwks off answers 401 `integrity_required` — ADR 0040 says gated endpoints return 503 `unavailable` while integrity is on; the layer now maps `KeysUnavailable` to 503 `unavailable` (logged `integrity_unavailable`), test `story_4_3_ac2_keys_unavailable_is_503_unavailable`. A token failure is still 401 as the intent says.
  - `[medium]` `[patch]` Blind: enforcement ignores the `appcheck_jwks` row — same root cause as above; with the 503 mapping the ADR 0040 behaviour holds when that row or switch is off.
  - `[low]` `[patch]` Blind: misconfiguration silent at startup — `build_integrity` now logs `appcheck_not_configured` with `config_missing` or the outbound client's code.
  - `[low]` `[reject]` Blind: half a config is accepted, app-id shape unchecked — the intent says both variables are optional; the new startup warning covers the operator signal; shape validation adds a rule the spec does not ask for.
  - `[false]` `[reject]` Blind: missing `iat`/`nbf`/skew checks — AD-13 and the intent list exactly the checks (alg, kid, signature, iss, aud, sub, exp); none is missing from the code.
  - `[low]` `[reject]` Blind: no size cap on the header before decoding — hyper already caps header size; base64+JSON of a few KB is cheap; adding a cap is a new guard for an unshown problem.
  - `[maybe-false]` `[defer]` Blind/Edge: KeyCache mutex held across the JWKS fetch — moved unchanged from the story 4-2 Firebase cache; settle by a test with a slow source and concurrent cache hits. Deferred (medium, unverified).
  - `[medium]` `[patch]` Blind/VerifGap: equivalence test never compares a `true` — added `Integrity::from_register(rows, approved)` (Default delegates) and `story_4_3_ac3_from_register_enforces_exactly_when_get_config_serves_true` with an all-approved register.
  - `[false]` `[reject]` Blind: public-route test asserts too little — it runs every public route against an enforced, unconfigured state where the layer would always answer 401, so a mis-applied layer fails the test.
  - `[low]` `[reject]` Blind: log test covers 4 of 9 codes — every code goes through the same `reject` call; the log shape is proven by those 4.
  - `[false]` `[reject]` Blind: secured-route guard works one way — `story_4_3_routes_secured_equals_contract_security` compares every served route with the contract, and `contract_routes` forces a new contract operation into `ROUTES` once its pending marker goes.
  - `[low]` `[defer]` Blind: docs and deployment config do not name the new variables — bookkeeping files (D-1); recorded for the learn step.
  - `[low]` `[reject]` Blind: non-ASCII header reads as missing, duplicate header untested — both still answer 401 `integrity_required`; only the logged code differs.
  - `[medium]` `[patch]` Edge: KeysUnavailable → 401 instead of 503 — same root cause as the first row; patched there.
  - `[maybe-false]` `[reject]` Edge: refresh under the mutex — duplicate of the deferred KeyCache row (logged there).
  - `[low]` `[patch]` Edge: no startup signal for half config or client failure — same as the startup-warning patch.
  - `[medium]` `[patch]` VerifGap: `build_integrity` wiring never run configured — added `tests/appcheck_startup.rs` (`#[sqlx::test]`): configured → 200, no header → 401, either variable missing → 401 with a valid token.
  - `[low]` `[patch]` VerifGap: equivalence test only checks the unapproved case — same as the `from_register` patch.
  - `[low]` `[patch]` VerifGap other: keys-unavailable HTTP status untested — covered by the new 503 test.
  - `[false]` `[reject]` Intent: config-to-verifier wiring untested — now covered by `appcheck_startup.rs`.
  - `[false]` `[reject]` Intent: default `Integrity` never exercised at HTTP — `from_register` is the Default's code path and is now tested with an approved register; HTTP tests may override rows (intent allows it).
  - `[low]` `[reject]` Intent: `AppCheckKeySource` not in an HTTP test — it is tested with a scripted transport in the integrations crate (URL, max-age, refusal before I/O); the HTTP layer sees only the `KeySource` trait.
  - `[false]` `[reject]` Intent: B1 vs B2 (`appcheck_jwks` not part of enforced) — the intent defines enforced as the `/config` switch; the 503 patch gives the ADR 0040 behaviour for the row.
  - `[low]` `[reject]` Intent: outbound client failure reported as `appcheck_not_configured` without a log — now logged at startup; the per-request code is acceptable fail-closed behaviour.
  - `[false]` `[reject]` Intent: padded project number accepted — the intent requires ASCII digits after trimming like every other `SIMIAN_*` value; the trimmed value is digits only.

### 2026-12-07 — Review pass (follow-up, round 4, after rebase onto `2483df2`)
- verdicts: 25 findings — high 0, medium 5, low 9, false 7, maybe-false 4
- findings:
  - `[medium]` `[patch]` Blind: a made-up `kid` with a failing refetch answers 503 although cached keys are fresh — `KeyCache::key` propagated the refetch's `Unavailable`; it now returns `UnknownKey` (401 `integrity_required`). Test `story_4_3_ac2_unknown_kid_with_failed_refetch_is_unknown_key`.
  - `[low]` `[reject]` Blind: failed App Check requests are not rate-limited and log one warn each — the intent puts the layer before `AuthUser`, and rate limits (4-4) are excluded; public abuse is limited at the edge (ADR 0039). Sampling logs adds a new mechanism.
  - `[false]` `[reject]` Blind: header `typ` not checked — AD-13 and the intent list the checks exactly; `typ` is not one, and it adds no security over `alg` + signature.
  - `[low]` `[reject]` Blind: outbound client build failure gives 401, not 503 — it cannot happen with a valid build (the client builds from static config); covered by the startup log. A new branch for an unshown failure.
  - `[false]` `[reject]` Blind: spec still promises 401 where the code answers 503 — carried from the first pass: the 503 follows ADR 0040 and is recorded in the triage log and Auto Run Result; the fix would edit this spec.
  - `[low]` `[defer]` Blind: decisions only in Design Notes, no ADR — assumptions are in this spec and the result; ADR 0038/0040 consequence notes belong to the learn step (bookkeeping).
  - `[medium]` `[patch]` Blind/VerifGap: log test misses the 503 event — `appcheck_logs.rs` now sends a request with a failing key source and asserts one `integrity_unavailable` line with `appcheck_keys_unavailable` and no token.
  - `[false]` `[reject]` Blind: full test run never finished, `auth_me` 503s untraced — this round ran every `simian-api` test binary (40) against `postgres:16`; all pass, `auth_me` included.
  - `[low]` `[patch]` Blind: `outbound_client` documented as shared but builds a new one per call — doc comment corrected.
  - `[low]` `[reject]` Blind: app ids from another project accepted — shape checks are not in the intent; the first pass rejected the same.
  - `[medium]` `[patch]` Edge: unknown kid + failed refetch → 503 — same root cause as the first row.
  - `[medium]` `[patch]` Edge: attacker-chosen kid reads as an outage once per 60 s — same root cause as the first row.
  - `[maybe-false]` `[reject]` Edge: stale keys kept past 6 h while fetches fail — by design (story 4-2: a failed fetch keeps stale keys and backs off); a retired key still requires Google's private key to sign; would be low.
  - `[maybe-false]` `[reject]` Edge: 6 h cap applies only on a successful fetch — duplicate of the row above.
  - `[false]` `[reject]` Edge: `KeysUnavailable` 503 vs intent 401 — carried from the first pass (ADR 0040).
  - `[false]` `[reject]` Edge: logs other than `integrity_rejected` — the intent limits what a rejection logs; the 503 and startup events carry no token, app id or header, now asserted for the 503.
  - `[maybe-false]` `[defer]` VerifGap: `build_integrity`'s production source branch is never run — needs transport injection into `prepare`; deferred (medium, unverified).
  - `[medium]` `[patch]` VerifGap other: test helpers take `Integrity::default()` from the register, so approving the `firebase` row would turn every story 4-2 `/me` test red — `support/auth.rs` `state` now pins `rows_approved: false` (public-route helper in `support/mod.rs` is unaffected).
  - `[low]` `[reject]` VerifGap other: `assert_integrity_required` validates PATCH replies against the GET response — both share the `Unauthenticated` response, so validation is identical.
  - `[false]` `[reject]` Intent: A1 vs A2 (503 on keys unavailable) — carried from the first pass.
  - `[low]` `[reject]` Intent: enforcement tested with `rows_approved` overridden — the intent allows the override; `from_register` equivalence is unit-tested.
  - `[low]` `[reject]` Intent: `OutboundClient` key fetch tested only in the integrations crate — carried from the first pass.
  - `[low]` `[reject]` Intent: startup `appcheck_not_configured` event not log-asserted — the HTTP outcome is tested in `appcheck_startup.rs`; a capture test for a startup log adds a new harness for a warn line.
  - `[maybe-false]` `[reject]` Intent: D2 (client build failure) untested — same as the low reject above; cannot be reached with a valid build.
  - `[false]` `[reject]` Intent: `secured` flag vs contract `security: []` — carried: `story_4_3_routes_secured_equals_contract_security` ties them.

## Design Notes

- Enforcement follows the served switch (not the raw flag, whose default is `true`): today the `firebase` row is `Not checked`, so `/config` tells the app integrity is off; enforcing anyway would 401 every `/me` call from an app that was told not to attest. Recorded as an assumption.
- Not configured while enforced fails closed, like `auth_not_configured` in story 4-2.
- The layer runs before `AuthUser`, so a request missing both tokens gets `integrity_required`; the client refreshes App Check and retries once (FR-54.AC-3), then sees `unauthenticated` if the ID token is bad.

## Verification

**Commands (from `backend/`):**
- `cargo fmt --all --check` -- clean
- `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` -- clean
- `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- all pass

## Auto Run Result

Status: done (round 3; rounds 1 and 2 timed out, round 2 inside the final test run. Round 3 re-applied the round-2 discarded patch unchanged and ran the verification.)

**Summary:** Secured routes (`GET|PATCH /me`, every `ROUTES` entry with `secured: true`) now pass an App Check layer. While `integrity.enabled` is on exactly as `GET /config` serves it, a missing, blank or invalid `X-Firebase-AppCheck` token gets 401 `integrity_required` before the handler and `AuthUser` run. Keys come only through `OutboundClient` (`appcheck_jwks`) and use the Firebase key cache, now shared. If the keys cannot be fetched, the route answers 503 `unavailable` (ADR 0040).

**Files changed:**
- `backend/crates/integrations/src/appcheck/{mod,tests}.rs`: `AppCheckKeySource`, `AppCheckVerifier`, `AppCheckError` with stable codes, and unit tests.
- `backend/crates/integrations/src/firebase/mod.rs`: extracted the shared `KeyCache` (optional max-age cap), `fetch_jwks`, `split_rs256` and `verify_rs256`.
- `backend/crates/integrations/src/lib.rs`, `firebase/qa_tests.rs`: module wiring and test updates.
- `backend/crates/api/src/integrity/mod.rs`: `Integrity` (`from_register`, `enforced`) and the `require` middleware.
- `backend/crates/api/src/lib.rs`: `Route.secured`, the layer on secured routes, `AppState.integrity`, `prepare_with_sources`, `build_integrity` (logs `appcheck_not_configured` at startup), and a shared `outbound_client`.
- `backend/crates/api/src/config.rs`: `SIMIAN_FIREBASE_PROJECT_NUMBER` and `SIMIAN_APPCHECK_APP_IDS`.
- `backend/crates/api/src/config/flags.rs`: `FlagsCache: From<Flags>`.
- `backend/crates/domain/src/flags/mod.rs`: `rows_approved`, the approval half of `client_switches`.
- `backend/crates/api/tests/appcheck.rs`, `appcheck_logs.rs`, `appcheck_startup.rs`, `support/appcheck.rs`, `support/auth.rs`, and the `AppState` literals in other tests.

**Review findings:** 25 findings: 9 patched (3 root causes plus their duplicates), 2 deferred (the KeyCache lock held across a fetch; docs and deploy variables), 14 rejected (reasons are in the triage log).

**Follow-up review recommended:** true. 3 medium entries were patched (high 0, medium 3, low 0 at entry verdict). The unverified risk: answering 503 on `KeysUnavailable` departs from the intent's "any failure → 401" wording, on the authority of ADR 0040. A reviewer should confirm this reading.

**Verification:**
- `cargo fmt --all --check`: clean.
- `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test --workspace --no-fail-fast` against a local `postgres:16` (round 3): every binary passed except two `auth_me` (story 4-2) tests, which got 503 after 121 s while the machine was loaded (DB pool timeout). Re-run alone, `auth_me` passed 7 of 7, and `appcheck` (13), `appcheck_logs` (1) and `appcheck_startup` (1) passed. The full run was stopped by the 30 min limit inside `simian-seed`; its remaining binaries (`acceptance`, `qa_verify`, `seed`, `systems`, `verify`) and the workspace doc tests were run separately and passed.
- Every matrix row has a passing HTTP test in `tests/appcheck.rs`.

**Residual risks:**
- The KeyCache lock is held across a fetch (deferred).
- Production enforcement stays off until the `firebase` register row is `Approved`.
- The deploy must set the two new variables, or enforced requests fail closed.

### Round 4 (follow-up pass)

**Cause of the round-3 failure:** `merge_pr` lost a race: `main` moved (story 4-5, `2483df2`) while the PR was merging ("Base branch was modified"). No code fault. The branch was rebased onto `2483df2` with no conflicts (4-5 touches only `mobile/` and its spec).

**Follow-up review:** 25 findings (high 0, medium 5, low 9, false 7, maybe-false 4). Patched: 3 root causes plus a doc comment:
- `backend/crates/integrations/src/firebase/mod.rs`: `KeyCache::key` answers `UnknownKey` when an unknown-`kid` refetch fails while cached keys are fresh. Before, a made-up `kid` read as an outage (503) once per 60 s. Test in `appcheck/tests.rs`.
- `backend/crates/api/tests/support/auth.rs`: `state` pins `rows_approved: false`, so approving the `firebase` register row does not turn the story 4-2 `/me` tests red.
- `backend/crates/api/tests/appcheck_logs.rs`: asserts the 503 `integrity_unavailable` log line and that it leaks no token.
- `backend/crates/api/src/lib.rs`: the `outbound_client` doc comment no longer says "shared".
Deferred: the untested production branch of `build_integrity` (medium, unverified). Rejections and their reasons are in the triage log.

**Follow-up review recommended:** false. This was a follow-up pass and no `high` was patched (patched at entry verdict: high 0, medium 3, low 1).

**Verification (round 4):**
- `cargo fmt --all --check`: clean.
- `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings`: clean.
- `cargo test -p simian-integrations`: pass.
- `DATABASE_URL=<local postgres:16> SQLX_OFFLINE=true cargo test -p simian-api --no-fail-fast`: all 40 binaries pass, `auth_me`, `appcheck`, `appcheck_logs`, `appcheck_startup` and `qa_appcheck` included.
- `cargo test -p simian-domain -p simian-store`: pass. `simian-seed` was not re-run: this round did not change it, and round 3 passed it.

**Residual risks:** unchanged from round 3, plus the deferred `build_integrity` wiring gap.
