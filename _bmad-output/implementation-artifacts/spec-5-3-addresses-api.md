---
title: 'Address CRUD with one default and one geocode per save'
type: 'feature'
created: '2026-12-07'
status: 'in-progress'
baseline_revision: '689a0f40fffb11a2df850524e3d970ebd5413f73'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
warnings: ['oversized']
deferred: []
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

## Design Notes

- ADR 0040 says "geocoding off: address save works without coordinates", but the story AC-3 and the contract (`location` required) say 503; the story wins (later, more specific). Recorded as an assumption.
- The Geocoding web service documents only the `key` query parameter; `OutboundClient` never logs URLs, so the key stays out of logs (C-9). The key in a query is an outbound requirement of Google, not our API.
- PATCH writes all four address fields (merged) and the new location in one UPDATE so text and coordinates never diverge; last writer wins.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean
- `cd backend && DATABASE_URL=postgres://simian@127.0.0.1:55453/postgres SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all green
- `cd backend && DATABASE_URL=<migrated db> cargo sqlx prepare --workspace --check` -- expected: up to date
