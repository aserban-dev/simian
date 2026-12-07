---
title: 'Address CRUD with one default and one geocode per save'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '689a0f40fffb11a2df850524e3d970ebd5413f73'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
warnings: ['oversized']
deferred:
  - summary: >-
      Google HTTP-200 error statuses (OVER_QUERY_LIMIT, OVER_DAILY_LIMIT, REQUEST_DENIED) all map to geocode_status_error and never hold or block System::Geocoding (S-5).
    evidence: |-
      OutboundClient acts only on HTTP 429/503/403/451; the adapter turns body statuses into Unavailable without telling SystemState. Fix needs a port to record a throttle or block from an adapter.
    location: >-
      backend/crates/integrations/src/geocoding/mod.rs:52
    severity: medium
  - summary: >-
      A transient failure can make up to 4 billable Google requests for one save, because OutboundClient retries every GET.
    evidence: |-
      retry::idempotent(&Method::GET) is true, so removing .idempotent() does not stop retries; a no-retry option on OutboundRequest is new client surface. The Geocoder port is still called once per request.
    location: >-
      backend/crates/integrations/src/geocoding/mod.rs:89
    severity: medium
  - summary: >-
      Approximate matches (partial_match, APPROXIMATE location_type) are accepted as exact delivery points.
    evidence: |-
      parse_response takes the first OK result. Whether to reject partial matches with 422 is a product decision the intent does not settle.
    location: >-
      backend/crates/integrations/src/geocoding/mod.rs:52
    severity: medium (unverified)
  - summary: >-
      No per-user cap on addresses and no write bucket for address saves, so one user can drive paid geocodes.
    evidence: |-
      Story 4-4 classify gives /me/addresses only the general bucket; the intent sets no cap.
    location: >-
      backend/crates/api/src/addresses/mod.rs
    severity: medium
  - summary: >-
      Two concurrent PATCHes to different address fields can undo each other.
    evidence: |-
      The handler reads and merges the row outside the write transaction; the spec accepts last writer wins per row.
    location: >-
      backend/crates/api/src/addresses/mod.rs:255
    severity: medium
  - summary: >-
      A geocoder hold of up to 60 s is waited in line inside the request.
    evidence: |-
      OutboundClient's designed MAX_INLINE_WAIT (story 2-4); the handler adds no deadline of its own.
    location: >-
      backend/crates/integrations/src/geocoding/mod.rs:86
    severity: medium
  - summary: >-
      ADR 0040 still says address save works without coordinates when geocoding is off; this story answers 503.
    evidence: |-
      Needs an ADR amendment (D-2) by Aglaia (Knowledge Keeper) or Loredan (Architect); docs are bookkeeping on a story branch.
    location: >-
      docs/adr/0040-flags-table-kill-switches-and-shared-outbound-client.md:30
    severity: medium
  - summary: >-
      Server-side text rules (200-char max, NUL, whitespace-only, unknown members) are not in the contract.
    evidence: |-
      AddressCreate/AddressPatch have only minLength 1 and no additionalProperties false; the contract shapes are fixed for this story.
    location: >-
      backend/openapi/simian.yaml
    severity: low
  - summary: >-
      No test captures logs for address_geocode_failed / address_store_failed, and store failures on POST/PATCH/DELETE are untested.
    evidence: |-
      Handlers log only event and error_code by reading; only GET store-down has a test.
    location: >-
      backend/crates/api/tests/addresses.rs
    severity: low
---

<intent-contract>

## Intent

**Problem:** The contract (story 5-1) declares `GET|POST /me/addresses` and `PATCH|DELETE /me/addresses/{id}` as pending `5-3-addresses-api`; nothing stores addresses, so checkout (5-5) has no geocoded destination.

**Approach:** Add the `addresses` table (one owning store module), a domain `Geocoder` port with a Google Geocoding adapter that calls only through `OutboundClient` as `System::Geocoding`, and four handlers behind `AuthUser` that geocode once on create/edit, keep exactly one default, and filter every query by the caller's `user_id`.

## Boundaries & Constraints

**Always:** every address query has `user_id = $caller` (C-B4, NFR-S4); another user's or unknown id is 404 `not_found`; geocode only in `POST` and in a `PATCH` that carries any of `street`, `city`, `postcode`, `country`, and at most once per request; nothing is written when geocoding fails; responses validate against `openapi/simian.yaml`; remove the four `x-simian-pending: 5-3-addresses-api` markers; logs carry only C-9 fields (never address text, coordinates, user id, URL or key); ids are UUID v7; SQL only as checked `sqlx::query!` in `store::addresses` with `.sqlx/` committed; API key from `SIMIAN_GEOCODING_API_KEY` only (C-4), Debug-redacted.

**Never:** geocode on `GET` or anywhere else; a stub handler; a second HTTP client; a test that contacts Google (T-3); storing an address without coordinates; changing other markers, the contract shapes, or bookkeeping files.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| First create | no addresses, `is_default` absent/false | 201 `Address`, `is_default: true`, one geocode | — |
| Create default | has default A, `is_default: true` | 201 new default; A now false | — |
| Create non-default | has default A | 201 `is_default: false`; A stays default | — |
| Bad body | missing/blank field, bad country, unknown or null member, non-object, `{}` on PATCH | 400 `validation_failed` with `fields`; no geocode, no row | — |
| No match | geocoder `ZERO_RESULTS` | 422 `geocode_no_match`, no row written/changed | — |
| Geocoder down | switched off, throttled, blocked, not approved, timeout, non-200, error status, no key configured | 503 `unavailable`, nothing written | log `address_geocode_failed` + `error_code` |
| PATCH name only / `is_default` only | owned address | 200, no geocode, location unchanged | — |
| PATCH address field | owned address | merged text geocoded once; fields + location saved together | — |
| PATCH `is_default: true` | owned non-default | it becomes default; old default false | — |
| PATCH `is_default: false` on default | others exist / only one | oldest other (created_at, id) becomes default / stays default | — |
| DELETE default | others exist | 204; oldest remaining becomes default | — |
| Not owned / unknown / malformed id | PATCH or DELETE | 404 `not_found`; no geocode | — |
| List | any | 200 `AddressList`, oldest first; no geocode | store down → 503 |

</intent-contract>

## Code Map

- `backend/openapi/simian.yaml:574,600,638,675` -- the four `x-simian-pending: 5-3-addresses-api` lines to delete; `Address`, `AddressCreate`, `AddressPatch`, `AddressList`, `GeoPoint` schemas (~1473-1570) are fixed.
- `backend/crates/api/src/lib.rs` -- `ROUTES` table (add 4 routes), `AppState` (add `geocoder`), `prepare_with`/`build_auth` (build `OutboundClient` over `PgSystemState` + `FlagsCache` the same way), `problem`, `validation_failed`.
- `backend/crates/api/src/auth/me.rs` -- pattern for a handler: `AuthUser`, `Bytes` body, manual JSON validation into 400s.
- `backend/crates/api/src/config.rs` -- `Config::from_lookup`; add optional `geocoding_api_key` (trimmed, blank = None, Debug redacted).
- `backend/crates/store/src/users/mod.rs`, `store/src/lib.rs` (`bounded`, `StoreError`) -- store patterns and per-call timeout (C-8).
- `backend/crates/integrations/src/firebase/mod.rs` (`GoogleKeySource`) and `firebase/qa_tests.rs` (`ScriptedTransport`, `OpenState`, `OutboundClient::with_parts`) -- adapter and test harness pattern.
- `backend/crates/integrations/src/http/policy.rs` -- `System::Geocoding` already pinned to `maps.googleapis.com`; register row `geocoding` is `Approved`.
- `backend/crates/api/tests/support/auth.rs` -- `state()`, `token()`, `call_bearer`, `assert_contract`; AppState literals also in `contract_routes.rs`, `logging.rs`, `config_flags.rs`, `qa_auth_db.rs` need the new field.
- `backend/crates/api/tests/contract_orders.rs`, `contract_routes.rs` -- must stay green after removing markers.
- `terraform/envs/prod/main.tf:99` -- already maps `SIMIAN_GEOCODING_API_KEY` to secret `simian-geocoding-api-key`.

## Tasks & Acceptance

**Execution:**
- `backend/migrations/0010_addresses.sql` -- `addresses(id uuid PK, user_id → users ON DELETE CASCADE, name/street/city/postcode text non-blank, country CHECK ^[A-Z]{2}$, is_default bool, lat/lng double in range, created_at)`, partial unique index one default per user, index `(user_id, created_at, id)`.
- `backend/crates/domain/src/address/mod.rs` (+ `lib.rs`) -- `GeoPoint` (range-checked), `GeocodeQuery`, `GeocodeError {NoMatch, Unavailable(code)}`, `Geocoder` port (boxed future), `validate_create`/`validate_patch` returning field→reason; unit tests.
- `backend/crates/integrations/src/geocoding/mod.rs` (+ `tests.rs`, `lib.rs`) -- `GoogleGeocoder<T>`: GET `https://maps.googleapis.com/maps/api/geocode/json` with form-urlencoded `address`, `components=country:CC`, `key`; marked idempotent; maps `OK`→first result location, `ZERO_RESULTS`→NoMatch, else Unavailable; `ApiKey` redacted.
- `backend/crates/store/src/addresses/mod.rs` (+ `lib.rs`) -- `list`, `get`, `create`, `update`, `delete`, each `user_id`-scoped, default rules in one transaction locking the user row (`SELECT … FROM users WHERE id=$1 FOR UPDATE`); `.sqlx/` regenerated.
- `backend/crates/api/src/addresses/mod.rs` -- the four handlers; JSON body validation; 404 before geocoding on PATCH; map errors to 400/404/422/503.
- `backend/crates/api/src/{lib.rs,config.rs}` -- routes, `AppState.geocoder: Option<Arc<dyn Geocoder>>`, built in `prepare_with` when the key is set, else `warn!(event="geocoding_not_configured")`.
- `backend/crates/api/tests/addresses.rs` -- DB tests with a counting fake geocoder covering the matrix, every response contract-checked; update AppState literals in other tests.
- `backend/openapi/simian.yaml` -- delete the four markers; regenerate nothing else (client unaffected by an `x-` extension; confirm with `tool/generate.sh` diff if java present).

**Acceptance Criteria:**
- Given a signed-in user, when they create, edit and delete addresses, then each call succeeds on their own rows, another user's id is 404, and after every call exactly one of their addresses is default when any exist (AC-1).
- Given create or an address-field edit, when it succeeds, then the geocoder was called exactly once and the stored location is returned; given a list, or a name/default-only edit, then the geocoder was not called (AC-2).
- Given the geocoder finds no match, then 422 `geocode_no_match` and the table is unchanged; given it is switched off, throttled or unavailable, then 503 `unavailable` and the table is unchanged (AC-3).
- Given the OpenAPI contract, when `contract_routes` runs, then the four address operations are served and no longer pending.

## Spec Change Log

## Review Triage Log

### 2026-12-07 — Review pass
- verdicts: 27 findings — high 0, medium 9, low 15, false 1, maybe-false 2
- findings:
  - `[medium]` `[defer]` Blind: Google 200-body error statuses never hold/block the system — needs a SystemState hook from the adapter; deferred.
  - `[low]` `[reject]` Blind: INVALID_REQUEST answers 503 not 422 — inputs are validated first; rare, and choosing 422 needs a new mapping.
  - `[maybe-false]` `[defer]` Blind: approximate matches accepted — settle by a product decision on partial_match; deferred medium (unverified).
  - `[medium]` `[defer]` Blind: OutboundClient GET retries can bill several calls — GET retries regardless of `.idempotent()`; a no-retry option is new surface; deferred.
  - `[medium]` `[defer]` Blind: no per-user cap or write bucket for address saves — outside the intent; deferred.
  - `[low]` `[defer]` Blind: server rules stricter than the contract — contract shapes fixed this story; deferred.
  - `[medium]` `[defer]` Blind: ADR 0040 contradicts 503 — docs are bookkeeping; deferred.
  - `[low]` `[reject]` Blind: values stored untrimmed / control chars — stored as sent; rare, fix changes semantics.
  - `[low]` `[reject]` Blind: country shape-only check — Google answers no match (422); an ISO list adds data for little gain.
  - `[low]` `[reject]` Blind: gone() 401 on POST vs 404 on PATCH/DELETE — only when the user row is deleted mid-request.
  - `[medium]` `[defer]` Blind: concurrent PATCHes to different fields lose one — spec accepts last writer wins; deferred.
  - `[low]` `[defer]` Blind: C-9 logging untested — deferred with store-failure coverage.
  - `[medium]` `[patch]` Blind: build_geocoder wiring untested — added `story_5_3_ac2_startup_wires_geocoder_from_simian_variable`.
  - `[medium]` `[patch]` Blind: concurrent default changes untested — added `story_5_3_ac1_concurrent_first_creates_keep_one_default`.
  - `[false]` `[reject]` Blind: spec verification URL/Code Map/oversized notes — fix is to edit this build's spec.
  - `[medium]` `[defer]` Edge: Google 200 error statuses not throttled — same root as Blind #1.
  - `[medium]` `[defer]` Edge: a hold can block the request ~60 s — OutboundClient's designed inline wait (story 2-4).
  - `[low]` `[reject]` Edge: bad body on a foreign id is 400 not 404 — reveals nothing about ownership; matrix row assumes a valid body.
  - `[low]` `[reject]` Edge: gone() mismatch — same as Blind #10.
  - `[medium]` `[defer]` Edge: concurrent PATCH lost update — same as Blind #11.
  - `[medium]` `[defer]` Edge: retries break "once per save" claim — same as Blind #4.
  - `[low]` `[reject]` Edge: 400-before-404 claim — same as Edge #3.
  - `[medium]` `[patch]` Gap: production geocoder wiring has no test — same patch as Blind #13.
  - `[medium]` `[patch]` Gap: user-row lock has no concurrency test — same patch as Blind #14.
  - `[low]` `[reject]` Intent: blocked/not approved not shown at the API — adapter tests cover them; the handler maps every Unavailable alike.
  - `[low]` `[defer]` Intent: store failures on POST/PATCH/DELETE untested — deferred with logging coverage.
  - `[maybe-false]` `[reject]` Intent: delete between ownership read and update geocodes once then 404 — still at most one geocode; would be low only.

## Design Notes

- ADR 0040 says "geocoding off: address save works without coordinates", but the story AC-3 and the contract (`location` required) say 503; the story wins (later, more specific). Recorded as an assumption.
- The Geocoding web service documents only the `key` query parameter; `OutboundClient` never logs URLs, so the key stays out of logs (C-9). The key in a query is an outbound requirement of Google, not our API.
- PATCH writes all four address fields (merged) and the new location in one UPDATE so text and coordinates never diverge; last writer wins.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean
- `cd backend && DATABASE_URL=postgres://simian@127.0.0.1:55453/postgres SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all green
- `cd backend && DATABASE_URL=<migrated db> cargo sqlx prepare --workspace --check` -- expected: up to date

## Auto Run Result

Status: done

**Summary:** `GET|POST /me/addresses` and `PATCH|DELETE /me/addresses/{id}` are served behind `AuthUser`. Every query is scoped by `user_id`, exactly one default is kept under a user-row `FOR UPDATE` lock and a partial unique index, and each create or address-field edit geocodes once through the Google adapter over `OutboundClient` (`System::Geocoding`). The four `x-simian-pending: 5-3-addresses-api` markers are removed. Round 1 timed out after writing the code; round 2 restored that work from the discarded patch, verified it, reviewed it and added two tests.

**Files changed:**
- `backend/migrations/0010_addresses.sql`: the `addresses` table, a one-default partial unique index and the `(user_id, created_at, id)` index.
- `backend/crates/domain/src/address/`: `GeoPoint`, `GeocodeQuery`, `GeocodeError`, the `Geocoder` port and body validation, with unit tests.
- `backend/crates/integrations/src/geocoding/`: `GoogleGeocoder` and the redacted `ApiKey`, with scripted-transport tests.
- `backend/crates/store/src/addresses/`: user-scoped `list`, `get`, `create`, `update` and `delete`, with the default rules.
- `backend/crates/api/src/addresses/mod.rs`: the four handlers.
- `backend/crates/api/src/{lib.rs,config.rs}`: the routes, `AppState.geocoder`, `build_geocoder`, `SIMIAN_GEOCODING_API_KEY`.
- `backend/crates/api/tests/addresses.rs`: 12 DB tests. The other test files only gain the new `AppState` field, and `contract_orders.rs` checks that the markers are gone.
- `backend/.sqlx/`: 11 query files.
- `backend/openapi/simian.yaml`: the four markers removed.

**Review:**
- 27 findings.
- 2 patches applied (both medium, and both test gaps): a concurrent first-create test and a startup wiring test.
- 9 items deferred (see frontmatter `deferred`).
- 15 rejected, each with its reason in the triage log.
- Follow-up review recommended: false. The patches only added tests, and no code path changed.

**Verification:**
- `cargo fmt --all --check`: clean.
- `cargo clippy --workspace --all-targets -D warnings`: clean.
- `cargo test --workspace --no-fail-fast` against PostgreSQL: green except three timeouts under load, in `qa_auth_db` (2) and `qa_systems` (1). Both targets pass when re-run alone, and those files are untouched apart from the new `AppState` field.
- The address target alone: 12/12.
- `cargo-sqlx` is not installed, so `prepare --check` did not run. Instead, every migration was applied to a scratch database and `simian-store` compiled online against it with `SQLX_OFFLINE=false`, and the offline build passed.

**Residual risks:**
- The deferred S-5 mapping of Google body statuses.
- Retries may bill extra calls.
- ADR 0040 needs an amendment: geocoding off now gives 503, not a save without coordinates.
- Docs (bookkeeping, for the learn step): `backend/CLAUDE.md` should add an "Addresses" section and drop `/me/addresses` from the pending list. `AGENTS.md` should mark `/me/addresses` as served by story 5-3. Pacala (DevOps) must set the `SIMIAN_GEOCODING_API_KEY` secret (already mapped in terraform).
