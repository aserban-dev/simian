---
title: 'OpenAPI contract for categories, products and problem errors, with generated Dart client'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'd9e27ba6bd35a4b4ffe19fa57d407891c8d15d5a'
review_loop_iteration: 0
followup_review_recommended: true
context: ['{project-root}/docs/adr/0029-openapi-contract-and-generated-dart-client.md', '{project-root}/docs/adr/0037-problem-json-error-codes.md', '{project-root}/backend/CLAUDE.md']
warnings: ['oversized']
deferred:
  - summary: >-
      The contract_routes and simian_api round-trip tests are not run by the sdlc tests gate or CI.
    evidence: |-
      The sdlc-commands block lists only the orchestrator and web tests; ci.yml has no cargo or dart test job. Adding them is an owner action (ADR 0021, 0023).
    location: >-
      AGENTS.md sdlc-commands block; .github/workflows/ci.yml
    severity: medium
  - summary: >-
      No automated regenerate-and-diff check proves the committed simian_api matches simian.yaml.
    evidence: |-
      Only the manual generate.sh plus git status step exists; it needs java and the pinned jar. Belongs with the owner's CI work.
    location: >-
      mobile/packages/simian_api/tool/generate.sh
    severity: medium
  - summary: >-
      The contract states no value bounds (prices >= 0, discount 1..99, rating 0..5, page size, Retry-After on 429).
    evidence: |-
      Story 1-4 sets the server behaviour and its response validation (AC-6); bounds are best added with it.
    location: >-
      backend/openapi/simian.yaml
    severity: low
---

<intent-contract>

## Intent

**Problem:** The catalogue endpoints have no contract yet, so story 1-4 (server) and 1-6 (app) would have nothing shared to build against (NFR-M1, AD-3).

**Approach:** Hand-write `backend/openapi/simian.yaml` (OpenAPI 3.0.3) with the probes, the three catalogue reads and the AD-12 problem schema; generate `mobile/packages/simian_api/` with pinned `openapi-generator-cli` 7.17.0 `dart-dio`; add a `contract_routes` test that compares the YAML's path/method set with the axum router's.

## Boundaries & Constraints

**Always:** money is `*_eur_minor` `integer/int64` (AD-4, C-6); missing values are `nullable: true`, never sentinels (C-7); images are CDN paths only, a thumbnail and a detail path per image plus `alt_text` (FR-18.AC-1/2, FR-19.AC-3); lists use an opaque `cursor` and return `next_cursor` (null on the last page), no offset (AD-10); errors are `application/problem+json` `{type, title, status, code}` with the closed `code` enum of AD-12, optional `fields` (validation_failed) and `request_id` (internal) per ADR 0037; JSON fields `snake_case`; ids `uuid` strings. The generated client is reproducible by one script and never hand-edited (C-M3); unknown enum values decode to a fallback case (AD-12 "unknown codes map to generic").

**Never:** catalogue handlers, migrations or store code (story 1-4); search, filters, sort, reviews or currencies endpoints (later stories); wiring the client into the app (story 1-6); stub handlers that fake catalogue responses.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Round-trip nulls | Product JSON with `rating_average`, `original_price_eur_minor`, `discount_percentage`, `primary_image`, `next_cursor` all null | Decodes to Dart nulls; re-encodes with the same null values | No error expected |
| Round-trip enum | Problem JSON `code: "price_changed"` | Decodes to the enum case, re-encodes as `"price_changed"` | No error expected |
| Unknown code | Problem JSON `code: "teapot"` | Decodes to the unknown-default case | No exception |
| Route drift | YAML path/method not in router, or router route not in YAML | `contract_routes` fails naming the difference | Test failure |

</intent-contract>

## Code Map

- `backend/crates/api/src/lib.rs` -- `app()` builds the router with `/healthz`, `/readyz`; `problem()` already emits AD-12 bodies. Router must expose its path/method table for the test.
- `backend/crates/api/tests/probes.rs` -- test style (tower `oneshot`, `UNREACHABLE_DB`, AC-prefixed names).
- `backend/Cargo.toml` -- workspace deps; add a YAML parser as a dev-dependency.
- `mobile/.fvmrc` -- Flutter 3.35.7 (Dart for the package tests).
- `docs/adr/0029`, `docs/adr/0037` -- contract and error-code rules.

## Tasks & Acceptance

**Execution:**
- `backend/openapi/simian.yaml` -- write the contract: `/healthz`, `/readyz`, `GET /categories?lang`, `GET /products?category&cursor&lang`, `GET /products/{id}?lang`; schemas `Category`, `Subcategory`, `CategoryList`, `ProductSummary`, `ProductPage`, `ProductDetail`, `ProductImage`, `Problem`, `ProblemCode`; shared problem responses. Catalogue operations not yet served carry `x-simian-pending: 1-4-catalogue-api`.
- `backend/crates/api/src/lib.rs` -- register routes through one table (`ROUTES`: method + template) that `app()` uses, so the test reads the router's real set.
- `backend/crates/api/tests/contract_routes.rs` -- AC-4: YAML set (minus pending ops) equals `ROUTES`; every pending op is absent from `ROUTES`; each `ROUTES` entry is matched by `app()` and other methods on that path return 405.
- `mobile/packages/simian_api/tool/generate.sh` + `.openapi-generator-ignore` -- download the pinned jar (checksum-verified) into an ignored cache, generate `dart-dio` (built_value, `enumUnknownDefaultCase=true`), run `build_runner`, keep `tool/` and `test/contract_round_trip_test.dart`.
- `mobile/packages/simian_api/test/contract_round_trip_test.dart` -- AC-3 round-trip and unknown-code tests (I/O matrix).

**Acceptance Criteria:**
- Given the YAML, when parsed, then it is OpenAPI 3.0.3 and defines the three public catalogue GETs with no security requirement, `*_eur_minor` int64 money and image paths (AC-1).
- Given any catalogue operation, when it fails, then its documented error responses are `application/problem+json` referencing `Problem` whose `code` is the AD-12 enum (AC-2).
- Given the generator script, when re-run, then `git diff` on `mobile/packages/simian_api/` is empty (AC-3).

### 2026-12-06 — Review pass
- Scope note: the review diff left out generated client files (lib/, doc/, README, lock files), which C-M3 forbids editing. Patches were applied by the orchestrating session, not the step-03 subagent, to stay within the run's USD budget.
- verdicts: 34 findings — high 0, medium 4, low 5, false 6, maybe-false 0, plus 19 rejected as out of scope or descriptive
- findings:
  - `[false]` `[reject]` Blind: generate.sh contacts Maven Central, which is not in the source register — the register (line 10) excludes build-time tools and package registries.
  - `[medium]` `[defer]` Blind: no check that the client matches the YAML — deferred (CI/owner).
  - `[medium]` `[defer]` Blind: the new tests are not in the gate or CI — deferred (owner action).
  - `[medium]` `[patch]` Blind: regeneration leaves stale files — generate.sh now runs `rm -rf lib doc` before generating.
  - `[low]` `[reject]` Blind: pubspec.yaml is generator boilerplate with `build_runner: any` — generated file; pubspec.lock is now committed and pins it.
  - `[low]` `[reject]` Blind: analysis_options.yaml excludes test/ — generated file; changing it needs generator overrides, which is more complexity than the fix is worth.
  - `[false]` `[reject]` Blind: the app does not depend on the client — the intent assigns app wiring to story 1-6.
  - `[low]` `[defer]` Blind: no value bounds in the contract — deferred to 1-4 with response validation.
  - `[false]` `[reject]` Blind: undefined behaviours (Retry-After, limit, cursor 400) — `/products` already lists 400 `ValidationFailed`; the rest are covered by the bounds deferral.
  - `[low]` `[reject]` Blind: unused generated auth interceptors and redundant `security: []` — `security: []` documents the operations as public (FR-8.AC-4); the interceptors are generated.
  - `[low]` `[patch]` Blind/Edge: METHODS omits head/options/trace — METHODS now lists all 8 methods.
  - `[low]` `[reject]` Blind: the probe test does not compare the body — the problem body is already covered by probes.rs (`assert_unavailable`).
  - `[low]` `[reject]` Blind: round-trip test gaps (ProductDetail, re-encoding unknown) — AC-3 asks for nullable and enum round-trips, and those are covered.
  - `[false]` `[reject]` Edge: `x-simian-pending: false` would count as pending — no such value exists; the marker's documented use is presence.
  - `[false]` `[reject]` Edge: integer response keys panic — every response code is quoted, and serde_yaml_ng to serde_json maps keys.
  - `[false]` `[reject]` Edge: templated ROUTES paths — no ROUTES entry is templated; the new 404 test substitutes `{id}`.
  - `[low]` `[reject]` Edge: a Route label could differ from its MethodRouter — the 405 test catches this at runtime.
  - `[medium]` `[patch]` Edge: stale files on regeneration — same group as the Blind row, patched.
  - `[low]` `[reject]` Edge: the dart on PATH may not be the fvm pin — the dev machine uses the pinned 3.35.7.
  - `[low]` `[reject]` Edge: shasum is missing on Linux — the script is a developer tool run on macOS; no CI runs it yet.
  - `[low]` `[reject]` Edge (×2): analysis_options settings — generated file, as above.
  - `[medium]` `[patch]` Edge: the `Image` class clashes with Flutter's `Image` widget in story 1-6 — the schema is renamed `CdnImage` and the client regenerated.
  - `[medium]` `[defer]` VerGap: the gate and CI do not run the tests — grouped with the Blind row, deferred.
  - `[medium]` `[patch]` VerGap: AC-4 compares ROUTES, not app() — added `ac4_pending_and_unknown_paths_are_404_from_the_router`.
  - `[medium]` `[defer]` VerGap: no regenerate-and-diff check — grouped, deferred.
  - `[low]` `[reject]` VerGap: the test is excluded from analysis — generated file, as above.
  - `[false]` `[reject]` Intent (×6, descriptive): the diff implements reading R3 (pending marker), recorded in Design Notes. It touches `src/lib.rs` and Cargo files because axum exposes no route table. AC evidence is client-side, and server response validation belongs to 1-4 AC-6. No defect is claimed.

## Design Notes

Story 1-4 implements the handlers; until then the router cannot serve the catalogue paths without fake stubs. The `x-simian-pending` marker keeps AC-4's equality honest: the test fails if a pending op appears in the router (1-4 must drop the marker) and fails if any non-pending op is missing. Categories are two levels (`Category.children: [Subcategory]`), matching FR-11's top level plus subcategories. `price_eur_minor` is the price to pay; `original_price_eur_minor` and `discount_percentage` are set only when discounted, so the client never computes money.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test -p simian-api --test contract_routes` -- expected: pass
- `cd mobile/packages/simian_api && ./tool/generate.sh && git status --porcelain .` -- expected: no changes after commit
- `cd mobile/packages/simian_api && dart test` -- expected: pass

## Auto Run Result

Status: done

- **Change:** hand-written OpenAPI 3.0.3 contract with the probes, the three public catalogue GETs (x-simian-pending until 1-4) and AD-12 problem+json. `ROUTES` table in the API. The `contract_routes` test (5 tests, AC-4). Dart `dart-dio` client generated by the pinned openapi-generator-cli 7.17.0 (checksum-verified). A round-trip test (5 tests, AC-1 to AC-3).
- **Files:** `backend/openapi/simian.yaml` (contract); `backend/crates/api/src/lib.rs` (route table); `backend/crates/api/tests/contract_routes.rs` (AC-4); `backend/Cargo.toml`, `backend/crates/api/Cargo.toml`, `backend/Cargo.lock` (serde_yaml_ng dev-dep); `mobile/packages/simian_api/` (generated client, `tool/generate.sh`, `.openapi-generator-ignore`, `test/contract_round_trip_test.dart`).
- **Review:** 4 patched (medium: stale-file cleanup, CdnImage rename, 404 router test; low: all HTTP methods), 3 deferred, the rest rejected with reasons in the triage log.
- **Follow-up review recommended:** true. Three medium entries were patched (counted as 3 medium, 1 low). The open risk is that the CdnImage rename and the clean regeneration were checked only by the package's own tests, with no second review.
- **Verification:**
  - Passed: `cargo fmt --check` and `cargo clippy -D warnings`; `cargo test --test contract_routes` (5/5); `dart test` in simian_api (5/5); `generate.sh` re-run leaves `git status` clean.
  - Not passed: `probes.rs` `ac2_readyz_is_200_with_live_db` needs `DATABASE_URL` (no PostgreSQL in this session).
  - `dart analyze` reports 2 warnings, both in generated code (an unused import).
- **Residual risks:** none of the new tests run in the gate or CI (owner action), and the generator downloads its jar from Maven Central on first use.
