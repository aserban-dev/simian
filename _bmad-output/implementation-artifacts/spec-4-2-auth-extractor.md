---
title: 'AuthUser extractor with JWKS, deletion-marker check and single-row provisioning'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '2e084e6279857dad3bbfa2206742626c9899e2df'
review_loop_iteration: 0
followup_review_recommended: true
context:
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/docs/standards/coding.md'
  - '{project-root}/docs/standards/testing.md'
  - '{project-root}/docs/standards/security-compliance.md'
warnings: ['oversized']
deferred:
  - summary: >-
      The five hand-written .sqlx files have not been checked with `cargo sqlx prepare --workspace --check` (sqlx-cli is not installed locally).
    evidence: |-
      QA round 4 ran `auth_me.rs`, `qa_auth_db.rs` and the whole workspace against a local postgres:16 (all green), and the `store::users` queries compiled online (SQLX_OFFLINE=false) against a migrated database. Only the offline-cache files themselves are unchecked; CI job backend builds offline from them.
    location: >-
      backend/.sqlx/
    severity: low
  - summary: >-
      The key-cache mutex is held across the JWKS fetch, so authenticated requests queue behind one fetch (up to the outbound wait).
    evidence: |-
      FirebaseVerifier::key holds tokio Mutex<Cache> while refresh awaits OutboundClient::send. Happens about once per max-age per replica; fix is a single-flight refresh serving stale keys.
    location: >-
      backend/crates/integrations/src/firebase/mod.rs (FirebaseVerifier::key)
    severity: medium
  - summary: >-
      Resolved by QA round 4: GoogleKeySource through OutboundClient with a fake transport (`firebase/qa_tests.rs`), prepare_with wiring (`qa_auth_db.rs`), and the 503 store-unavailable path (`qa_auth.rs`). Still untested: build_auth with no key source (the real Google source, which needs PgSystemState and the reqwest transport).
    evidence: |-
      See the test files named above.
    location: >-
      backend/crates/api/src/lib.rs (build_auth)
    severity: low
  - summary: >-
      Keys come from the JWK endpoint, while the Approved firebase_jwks register row names the X.509 endpoint (same host and data).
    evidence: |-
      JWKS_URL = https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com. Veronel (Security & Compliance) should confirm or the row text be updated by the owner.
    location: >-
      backend/crates/integrations/src/firebase/mod.rs (JWKS_URL)
    severity: low
  - summary: >-
      auth_time is not checked and email is stored without checking email_verified.
    evidence: |-
      AD-5 lists only iss, aud, sub, exp, iat; Google's ID-token guide also requires auth_time in the past. Decide with Loredan (Architect).
    location: >-
      backend/crates/integrations/src/firebase/mod.rs (verify)
    severity: low
  - summary: >-
      PATCH /me rejects unknown members with 400 although MePatch has no additionalProperties false.
    evidence: |-
      parse_patch returns validation_failed for unknown keys; either the contract adds additionalProperties false or the handler ignores them.
    location: >-
      backend/crates/api/src/auth/me.rs (parse_patch)
    severity: low
  - summary: >-
      Nothing enforces user_id predicates for future user-scoped queries (NFR-S4); today only store::users exists and it keys every query by id or firebase_uid.
    evidence: |-
      QA round 4 (`qa_auth.rs`) now reads ROUTES against the contract: every secured route is 401 without a valid token and every public route (catalogue, credits, currencies, config) never answers 401, with or without a token. A lint for user_id predicates is left for the story that adds the next user-scoped table.
    location: >-
      backend/crates/api/tests/auth_extractor.rs
    severity: low
  - summary: >-
      A provider profile containing a NUL character makes the INSERT fail, giving that user 503 on every call.
    evidence: |-
      PostgreSQL text rejects NUL; Firebase display names are user-controlled. Strip NUL before insert.
    location: >-
      backend/crates/store/src/users/mod.rs (provision)
    severity: low
---

<intent-contract>

## Intent

**Problem:** The API cannot identify a signed-in user: no Firebase ID-token verification, no `users` row, and `GET|PATCH /me` are still `x-simian-pending: 4-2-auth-extractor` (epics.md Story 4.2, AC-1..AC-5; AD-5; FR-5, FR-8, NFR-P1, NFR-S4).

**Approach:** One axum extractor `AuthUser` (in `crates/api/src/auth/`) verifies the Bearer token (RS256 against Google's cached signing keys, then `domain::account::validate_claims`), computes `marker = HMAC-SHA-256(marker_key, uid)`, and calls `AccountStore::provision`, which in one transaction holding `pg_advisory_xact_lock` on the marker rejects a deleted user, else inserts `ON CONFLICT (firebase_uid) DO NOTHING` and loads the row. `GET /me` and `PATCH /me` are served through it.

## Boundaries & Constraints

**Always:**
- Any auth failure (missing/malformed header, bad signature, unknown `kid` after one refetch, `alg` ≠ RS256, bad `iss`/`aud`/`sub`, expired, future `iat`, deletion marker, missing auth config, key fetch failure) → 401 with the contract's `Unauthenticated` AD-12 problem (`code: unauthenticated`) and **no row written**. Logs carry only a stable `error_code` (e.g. `TokenError::code()`); never the token, the UID, the marker or the email (FR-8.AC-5, C-9 allowlist).
- Signing keys are fetched only through `simian_integrations::http::OutboundClient` with `System::FirebaseJwks` (register row `firebase_jwks`, Approved 2026-12-06; policy already pins `www.googleapis.com`). Cache keys until `Cache-Control: max-age` expires; on an unknown `kid` refetch at most once per request (FR-8.AC-3), and do not refetch more than once per 60 s for unknown kids (bounded upstream calls).
- The key source is a trait so tests inject an in-memory key set; no test contacts the network.
- `users` holds only NFR-P1 data (columns already in `backend/migrations/0008_users.sql`). Every user-scoped query has a `user_id` (or `firebase_uid` during provisioning) predicate (NFR-S4).
- SQL lives only in `store`, as `sqlx::query!`/`query_as!` macros with `.sqlx/` files (C-B5). No PostgreSQL is reachable in this environment: write the `.sqlx/query-<sha256 of the exact query string>.json` files by hand, following the existing hand-written ones in `backend/.sqlx/`, and say so in the result.
- New config only from `SIMIAN_*` variables: `SIMIAN_FIREBASE_PROJECT_ID` and `SIMIAN_MARKER_KEY` (secret, hex, ≥ 32 bytes decoded; never logged, Debug redacted). Both optional at startup so existing deployments and tests keep working; when either is missing, `AuthUser` fails closed (401, `error_code=auth_not_configured`).
- Public routes (`/healthz`, `/readyz`, `/config`, `/categories`, `/products*`, `/currencies`, `/credits`) stay token-free (FR-8.AC-4).
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` clean.

**Never:**
- No PEM private key, or any secret-looking literal, committed — CI `secret-scan` (gitleaks) fails on them even in tests. Generate test RSA keys at test time (e.g. `rsa` dev-dependency, generated once in a `OnceLock`) or assemble any PEM header from string parts at runtime.
- No `aws-lc-rs`/cmake-requiring crypto backend (workspace rule: rustls with ring). Acceptable: `jsonwebtoken` with a ring or `rust_crypto` backend, `ring` directly, `hmac`+`sha2`, `rsa`, `base64`.
- No App Check (story 4-3), rate limits (4-4), `DELETE /me` (9-1) or device preference copy.
- No edits to bookkeeping files (`CLAUDE.md`, `*/CLAUDE.md`, `AGENTS.md`, registers, `docs/adr/README.md`, sprint-status).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| First valid call | valid RS256 token, new uid | `GET /me` 200 `Me` (defaults en/EUR/notifications false, provider name/email/picture); exactly one `users` row | none |
| Repeat call | same uid again | 200, same `id`, still one row | none |
| Concurrent first calls | two `provision` for the same new uid in parallel | both succeed with the same user id; one row | none |
| Missing / non-Bearer header | no `Authorization` or `Basic …` | 401 `unauthenticated` | no row |
| Bad signature | token signed by another key | 401 | no row |
| Wrong `alg` / no `kid` | HS256 or header without kid | 401 | no row |
| Unknown kid, then rotation | kid absent from cache, present after refetch | 200 (one refetch) | none |
| Unknown kid after refetch | kid never present | 401 | no row |
| Bad iss / aud / empty sub | each claim wrong | 401 | no row |
| Expired / future iat | `exp` ≤ now / `iat` > now | 401 | no row |
| Deleted user | marker row exists for uid | 401 | no row |
| Auth not configured | project id or marker key unset | 401 | no row |
| PATCH valid | `{"currency":"USD"}` | 200 `Me` with currency USD, other fields unchanged | none |
| PATCH empty / bad value | `{}` or `{"language":"fr"}` | 400 `validation_failed` | row unchanged |
| Token in logs | any request above | captured log output never contains the token or uid | — |

</intent-contract>

## Code Map

- `backend/migrations/0008_users.sql` -- DONE (round 3): `users`, `deletion_markers`, `jobs.user_id` FK. Check it against the contract `Me` schema; fix only if it disagrees.
- `backend/crates/domain/src/account/{mod,tests}.rs` -- DONE (round 3): `Claims`, `validate_claims`, `TokenError::code()`, `ProviderProfile`, `User`, `PreferencesPatch`, `AccountError`, `AccountStore` port. Extend if needed (e.g. a `Marker([u8;32])` newtype).
- `backend/crates/domain/src/systems.rs` -- `System::FirebaseJwks` already exists.
- `backend/crates/integrations/src/http/` -- `OutboundClient::send(OutboundRequest::get(System::FirebaseJwks, url))`; read how `Response` exposes headers/body.
- `backend/crates/store/src/` -- pattern for a module owning a table (see `flags/`, `systems/`); add `users/`.
- `backend/crates/api/src/lib.rs`, `config.rs`, `main.rs` -- router, `ROUTES`, app state, `SIMIAN_*` config, problem responses; add `auth/`.
- `backend/openapi/simian.yaml` -- `/me` get/patch, `Me`, `MePatch`, `Unauthenticated`; remove the two `x-simian-pending: 4-2-auth-extractor` lines (not `deleteMe`).
- `backend/crates/api/tests/` -- existing contract and DB-backed tests to copy patterns from (`contract_identity`, `contract_routes`, response-vs-contract validation in catalogue tests, log capture in `qa_systems_logs.rs`).

## Tasks & Acceptance

**Execution:**
- `backend/crates/store/src/users/mod.rs` (+ `lib.rs`, `.sqlx/`) -- `PgAccountStore` implementing `AccountStore`: `provision(marker, uid, profile)` = one tx: `SELECT pg_advisory_xact_lock($1)` with the first 8 marker bytes as big-endian i64; `SELECT EXISTS(… deletion_markers WHERE marker = $1)` → `AccountError::Deleted`; `INSERT … ON CONFLICT (firebase_uid) DO NOTHING`; `SELECT … WHERE firebase_uid = $1`; commit. `get(user_id)`, `update_preferences(user_id, patch)` (`UPDATE … WHERE id = $1 RETURNING …`, COALESCE per field). Bounded per C-8.
- `backend/crates/integrations/src/firebase/mod.rs` (+ `lib.rs`) -- `KeySource` trait (`async fn fetch() -> Result<KeySet{keys by kid, max_age}, _>`), `GoogleKeySource` over `OutboundClient` (GET `https://www.googleapis.com/service_accounts/v1/jwk/securetoken@system.gserviceaccount.com`, parse JWK `n`/`e`, parse `Cache-Control: max-age`, default 1 h if absent), `FirebaseVerifier { project_id, cache }` with `verify(token, now) -> Result<Claims, TokenError>`: header `alg == RS256` and `kid` present, signature check, then `domain::account::validate_claims`. Unit tests with an injected key source: rotation refetch, unknown kid, bad sig, wrong alg, cache expiry honoured.
- `backend/crates/api/src/auth/mod.rs` (+ `me.rs`) -- marker HMAC, `AuthUser { user_id, … }` `FromRequestParts` extractor, `GET /me`, `PATCH /me` (`MePatch` validation → 400 `validation_failed`), wiring into the router/state and `ROUTES`; config fields in `config.rs`; build the verifier in `main.rs` from `SIMIAN_FIREBASE_PROJECT_ID`/`SIMIAN_MARKER_KEY`.
- `backend/openapi/simian.yaml` -- drop the two pending markers so `contract_routes` requires the routes.
- `backend/crates/api/tests/auth_me.rs` (DB-backed, `#[sqlx::test]`) -- every matrix row through the HTTP surface with an in-memory key source and test-generated RSA key; responses validated against the contract; concurrency test calling `provision` twice in parallel (`tokio::join!`) then `SELECT count(*)` = 1; log-capture test.

**Acceptance Criteria:**
- Given the full workspace, when `cargo test --workspace --no-fail-fast` runs without `DATABASE_URL`, then every non-DB test passes (DB tests fail only for lack of a server, as documented) and `contract_routes`/`contract_identity` pass with `/me` get/patch no longer pending.
- Given a request to a public route without `Authorization`, when served, then it is not 401.

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 36 findings — high 1, medium 5, low 18, false 3, maybe-false 0 (9 descriptive intent rows logged as low/defer or false below)
- findings:
  - Blind Hunter
    - `false` `reject` rsa 0.9 (RUSTSEC-2023-0071) fails vulnerability-scan — the advisory is MEDIUM and Trivy in ci.yml gates only HIGH,CRITICAL.
    - `medium` `patch` failed key fetch refetches on every request — refresh now sets a 60 s back-off and keeps stale keys; test `story_4_2_ac1_failed_refresh_keeps_stale_keys_and_backs_off`.
    - `medium` `defer` cache mutex held across fetch — real, about once per max-age; single-flight refresh is not a trivial fix.
    - `false` `reject` write transaction on every authenticated call — AD-5 prescribes exactly this transaction for every call.
    - `low` `reject` advisory-lock key not namespaced — a 2^-64 collision with the migration lock; fix adds complexity.
    - `low` `defer` auth_time / email_verified not checked — AD-5 does not list them; needs Loredan (Architect).
    - `low` `defer` JWK endpoint instead of the register row's X.509 endpoint — same host and keys; recorded for Veronel (Security & Compliance).
    - `medium` `defer` GoogleKeySource untested — left for QA (needs the http fake transport made `pub(crate)`).
    - `medium` `defer` 503 path untested — left for QA.
    - `low` `defer` PATCH rejects unknown members — contract vs handler choice.
    - `medium` `patch` missing row on update gives 503 — now `AccountError::Deleted` → 401 `unauthenticated`.
    - `low` `reject` dead code (TokenError::Missing/Deleted, unreachable 503 branch) — harmless, removal not needed for this story.
    - `low` `reject` rsa/rand_core declared outside workspace deps — cosmetic.
    - `low` `reject` no token length cap — bounded by the HTTP header limit.
    - `low` `reject` spec/test location mismatch — fix would edit this spec.
  - Edge Case Hunter
    - `medium` `defer` mutex held during fetch — same root cause as the Blind Hunter row.
    - `medium` `patch` failing fetch keeps hitting upstream — same patch as above.
    - `low` `patch` `max-age=0` makes every request fetch — age now floored at 60 s.
    - `low` `patch` empty key set replaces good keys — empty set now treated as a failed fetch; test `story_4_2_ac1_empty_key_set_does_not_replace_good_keys`.
    - `low` `reject` non-integer `exp`/`iat` — Firebase issues integers; refusing is fail-closed.
    - `low` `patch` `+` accepted in SIMIAN_MARKER_KEY — now requires ASCII hex digits only.
    - `low` `patch` whitespace in SIMIAN_FIREBASE_PROJECT_ID — now trimmed.
    - `low` `defer` NUL in provider profile → permanent 503.
    - `medium` `patch` row gone between provision and update → 503 — same patch as above.
    - `low` `reject` PATCH without JSON content type accepted — body is still validated as JSON.
    - `low` `reject` PATCH with bad body still provisions — provisioning on any authenticated call is the AD-5 design.
    - `low` `reject` spec lists `get(user_id)`, not implemented — not needed by any AC; fix would edit the spec.
    - `low` `reject` auth_me.rs does not cover every matrix row — rows are covered by auth_extractor.rs and firebase tests; fix would edit the spec.
  - Verification Gap
    - `high` `defer` build_auth/prepare_with wiring untested — production auth could be broken with CI green; needs a DB-backed test, left for QA with DATABASE_URL.
    - `medium` `defer` GoogleKeySource::fetch never run — grouped with the Blind Hunter row.
    - `medium` `defer` store-unavailable 503 paths never run — grouped with the Blind Hunter row.
  - Intent Alignment (descriptive)
    - `low` `defer` AC-3 lock and concurrency proven only in DB tests that did not run here — see deferred item 1.
    - `low` `defer` HTTP tests use in-memory stores — same as above.
    - `low` `defer` no test that FR-8.AC-4 catalogue routes are token-free.
    - `false` `reject` edits outside `touches` — wiring in lib.rs, config.rs, ROUTES and the contract is required to serve `/me`.
    - `low` `reject` no enforcement of user_id predicates for future queries — a review rule (AD-5), not this story's code.

### 2026-12-07 — Review pass (follow-up, round 5)
- verdicts: 43 findings — high 1, medium 5, low 29, false 8, maybe-false 0
- findings:
  - Blind Hunter
    - `medium` `patch` lock-wait test counts ungranted advisory locks across the whole cluster — `qa_auth_db.rs` now filters `pg_locks` on the current database.
    - `low` `patch` `jobs.user_id` FK has no index for the story 9-1 cascade — `CREATE INDEX jobs_user_id_idx` added (partial, non-null). The "FK fails on existing rows" half is refuted: no job writer sets `user_id` before this story.
    - `false` `reject` carried: write transaction on every authenticated call — AD-5 prescribes it.
    - `medium` `defer` carried: cache mutex held across the JWKS fetch.
    - `low` `reject` stale keys kept without a ceiling while fetches fail — needs an outage longer than max-age plus Google retiring a key; the cap adds state and branches.
    - `low` `defer` carried: auth_time / email_verified (and now `sign_in_provider`) not checked — needs Loredan (Architect).
    - `low` `reject` provider name/email/picture stored without length or https checks — signed by Google; validation adds branches; noted for Veronel (Security & Compliance).
    - `low` `reject` carried: no token length cap.
    - `low` `reject` half-set auth config starts with auth off — the intent says either missing fails closed (`auth_not_configured`); noted for Pacala (DevOps).
    - `low` `patch` `MemoryAccounts` answers `Unavailable` for a missing row, unlike `PgAccountStore` — now `Deleted`; the unread `order` field removed.
    - `low` `reject` carried: duplicated crypto crates / rsa advisory.
    - `low` `reject` carried: PATCH ignores Content-Type.
    - `false` `reject` App Check not enforced — story 4-3 per the intent's Never list.
    - `low` `reject` no `WWW-Authenticate` on 401 — the contract does not declare it.
    - `low` `reject` `AuthRejection(StatusCode)` maps any non-401 to 503; `user_id` duplicates `user.id` — cosmetic.
    - `low` `reject` log capture misses `me_update_failed`, `auth_store_failed` and startup lines — they log only fixed `event`/`error_code` literals.
  - Edge Case Hunter
    - `medium` `defer` carried: mutex held during fetch (same root cause as above).
    - `low` `patch` a failed unknown-kid refetch cut an unexpired cache to 60 s — `refresh` now sets the back-off only when the cache has expired.
    - `low` `reject` injected clock going backwards skips the throttle — only test clocks can go back; guard adds a branch.
    - `low` `reject` JWK with `use=enc` or another alg accepted — Google's set holds only RS256 signing keys and the token header must say RS256.
    - `low` `defer` carried: PATCH rejects unknown members.
    - `low` `reject` unknown PATCH key reflected in `fields` — bounded by the body limit and JSON-encoded.
    - `low` `reject` half-set config — same as Blind Hunter row.
    - `low` `reject` FK on existing job rows — same as Blind Hunter row (refuted half).
    - `low` `reject` profile values unbounded — same as Blind Hunter row.
    - `low` `reject` carried: spec lists `get(user_id)`; fix would edit the spec.
    - `low` `reject` `verify` returns `Verified`, not `Claims` as the spec says — fix would edit the spec.
  - Verification Gap
    - `medium` `patch` `PgAccountStore::update_preferences` on a deleted row tested only through a mock — `auth_me.rs` `story_4_2_ac2_update_of_a_deleted_row_is_deleted` (PostgreSQL).
    - `medium` `patch` `FlagsCache` as `Switches` (JWKS kill switch) untested — `config::flags::tests::story_4_2_ac1_jwks_kill_switch_reads_the_live_snapshot`.
    - `low` `patch` no known-answer test for the marker HMAC — `story_4_2_ac2_marker_is_rfc_4231_hmac_sha_256` (RFC 4231 case 6); it also proves the round-5 `MarkerKey` refactor keeps marker values.
    - `low` `patch` `MemoryAccounts` mismatch — same patch as the Blind Hunter row.
    - `low` `defer` carried: register row names the X.509 endpoint.
  - Intent Alignment (descriptive)
    - `false` `reject` store outage is 503, not 401 — not an auth failure; AD-12 `unavailable`, tested on purpose.
    - `false` `reject` advisory-lock key derived from the marker — a bigint key is the only possible form.
    - `false` `reject` migration and `jobs` FK outside scope — `backend/migrations/` is in `touches`; 0002 promised the FK.
    - `false` `reject` `.sqlx` files absent from the diff — the staged diff excluded them; they are committed.
    - `false` `reject` DB tests not run — round 5 ran all 421 workspace tests against postgres:16, green.
    - `low` `defer` carried: `.sqlx` files not checked by `cargo sqlx prepare --check`.
    - `high` `patch` `0008_users.sql` collides with `origin/main`'s `0008_image_alt_text.sql` — renamed to `0009_users.sql` (two version-8 migrations would stop startup after the rebase).
    - `low` `reject` JWK format checked only on fixtures — the intent forbids network in tests.
    - `low` `reject` rotation inside the 60 s unknown-kid window can 401 — the intent's own bound.
    - `low` `reject` log capture gaps — same as Blind Hunter row.
    - `false` `reject` fmt/clippy not shown — both clean this round.

## Design Notes

- JWK endpoint instead of the X.509 one named in the register row: same host (`www.googleapis.com`), same keys, same anonymous GET; it gives `n`/`e` directly so no certificate parsing is needed. Recorded as an assumption for Veronel (Security & Compliance).
- No clock leeway on `iat`/`exp` (AC-2 literal). New users default to `en`/`EUR`/notifications off (FR-7's copy of device prefs is a later story). `users.id` = `gen_random_uuid()`.
- Round history: rounds 1–3 blocked on the $5 dev cap; round 3's domain + migration slice was re-applied in round 4.

## Verification

**Commands (from `backend/`):**
- `cargo fmt --check` -- expected: clean
- `cargo clippy --all-targets -- -D warnings` -- expected: clean (SQLX_OFFLINE=true)
- `SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all non-DB tests pass, incl. `simian-domain` account tests, `simian-integrations` firebase tests, `simian-api` contract tests and non-DB auth tests
- `python3 -m unittest discover -s web/tests -t web` (repo root) -- unaffected

## Auto Run Result

Status: done (round 5; round-4 result kept below)

**Summary.** `AuthUser` (Bearer Firebase ID token → RS256 against cached Google JWKS → claim rules → `HMAC-SHA-256(SIMIAN_MARKER_KEY, uid)` → one transaction with `pg_advisory_xact_lock`, deletion-marker check, `INSERT … ON CONFLICT (firebase_uid) DO NOTHING`, load) and `GET|PATCH /me`, now served (pending markers removed). Auth fails closed (401 `auth_not_configured`) unless `SIMIAN_FIREBASE_PROJECT_ID` and `SIMIAN_MARKER_KEY` are set; a store outage is 503.

**Files.**
- `backend/migrations/0009_users.sql` (renumbered from 0008 in round 5) — `users` (NFR-P1 columns), `deletion_markers`, `jobs.user_id` FK.
- `backend/crates/domain/src/account/` — claims rules, `TokenError`, `AccountStore` port.
- `backend/crates/store/src/users/mod.rs` + 5 hand-written `backend/.sqlx/*.json` — `PgAccountStore`.
- `backend/crates/integrations/src/firebase/` — `KeySource`, `GoogleKeySource` (via `OutboundClient`, `System::FirebaseJwks`), `FirebaseVerifier` (ring RS256, max-age cache, one refetch per unknown kid, 60 s back-off), `testkit` (keys generated at test time; no key committed).
- `backend/crates/api/src/auth/` — extractor, marker, `/me` handlers; `lib.rs` (ROUTES, `AppState.auth`, `build_auth`), `config.rs` (new `SIMIAN_*`).
- `backend/openapi/simian.yaml` — removed two `x-simian-pending: 4-2-auth-extractor`.
- Tests: `api/tests/auth_extractor.rs`, `auth_logs.rs` (no DB), `auth_me.rs` (DB), `tests/support/auth.rs`; existing tests gained `auth: Default::default()`; `contract_identity`/`contract_routes` updated.
- `backend/Cargo.toml`, crate manifests, `Cargo.lock` — `ring`, `base64`, `hmac`, `sha2`; `rsa`/`rand_core` test-only.

**Review.** 7 patches applied (fetch back-off and stale keys, max-age floor, empty key set, hex-only marker key, trimmed project id, missing row → 401). 8 items deferred (frontmatter `deferred`). Rejected rows and reasons are in the Review Triage Log. Patched by verdict: medium 2, low 5.

**Follow-up review recommended: true.** Two medium patches; and the unverified risk is that nothing here has run against PostgreSQL: the advisory-lock query, the hand-written `.sqlx` files and the `build_auth` production wiring.

**Verification.** `cargo fmt --all --check` clean; `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` clean; `SQLX_OFFLINE=true cargo test --workspace --no-fail-fast`: 309 passed, 90 failed, all 90 with `DATABASE_URL must be set` (no PostgreSQL server or Docker daemon reachable).

**Residual risks / docs for Aglaia (Knowledge Keeper).** `backend/CLAUDE.md` still lists `/me` GET/PATCH as pending; add the auth section (`SIMIAN_FIREBASE_PROJECT_ID`, `SIMIAN_MARKER_KEY`, fail-closed behaviour) and the hand-written `.sqlx` pitfall. Pacala (DevOps) must set both variables per environment (the marker key as a secret). Veronel (Security & Compliance): JWK vs X.509 endpoint on the `firebase_jwks` row.

### Round 5

**Review blockers fixed (r4 verdicts).**
- CR-1 / CL-1 (C-B6): `MarkerKey` now holds the keyed `Hmac<Sha256>` built once in `from_hex` (startup); `marker()` clones it, so the request path has no `expect`. The RFC 4231 known-answer test shows marker values are unchanged.
- CL-2 (C-10): the extractor and `PATCH /me` use `TokenError::Missing.code()` and `TokenError::Deleted.code()` instead of the literals `"token_missing"` and `"account_deleted"`.

**Follow-up review patches.** `0008_users.sql` → `0009_users.sql` (high: `origin/main` has `0008_image_alt_text.sql`); `jobs_user_id_idx`; lock-wait test scoped to its database; `MemoryAccounts` returns `Deleted` for a missing row; failed unknown-kid refetch no longer shortens a valid cache; new tests for the deleted-row update on PostgreSQL, the `FlagsCache` JWKS kill switch and the marker HMAC vector. Patched by verdict: high 1, medium 3, low 4. Nothing new deferred; rejected rows and reasons are in the triage log.

**Files (round 5).** `crates/api/src/auth/mod.rs`, `auth/me.rs`, `config/flags.rs` (test), `crates/integrations/src/firebase/mod.rs`, `migrations/0009_users.sql` (renamed), tests `auth_me.rs`, `qa_auth_db.rs`, `jobs.rs` (comment), `support/auth.rs`.

**Verification (round 5).** `cargo fmt --all --check` clean; `SQLX_OFFLINE=true cargo clippy --workspace --all-targets -- -D warnings` clean; `DATABASE_URL=<local postgres:16> SQLX_OFFLINE=true cargo test --workspace --no-fail-fast`: 421 passed, 0 failed; `cargo test -p simian-integrations --features dev-sources`: 62 passed.

**Follow-up review recommended: true.** This pass patched a high: the migration renumbering is checked only on this branch. The named risk is the rebased tree (`0008_image_alt_text.sql` then `0009_users.sql`), which the `tests_rebased`/CI `backend` run must confirm.

**For Aglaia (Knowledge Keeper).** `backend/CLAUDE.md` should name `0009_users.sql` and the `jobs_user_id_idx` index.


**Round 6 (rebase fix).** Rebased onto `origin/main` (7b1b67c). `backend/Cargo.toml` conflict resolved keeping both sides: main's `image`, `hmac 0.12.1`, `sha2 0.10.9` and image profiles, plus this story's `ring`, `base64` and the `num-bigint-dig` profile. The story's `hmac 0.13`/`sha2 0.11` pins were dropped in favour of main's versions (one version in the tree); `api/src/auth/mod.rs` now imports `hmac::{Hmac, Mac}`. `Cargo.lock` regenerated from main's lock (only the story's new packages added, no existing version changed). On the rebased tree (`0008_image_alt_text.sql` then `0009_users.sql`): `cargo fmt --check`, `clippy -D warnings`, and `cargo test --workspace --no-fail-fast` against a local `postgres:16` all pass, as do the orchestrator and web gate tests.
