---
title: 'OpenAPI contract for categories, products and problem errors, with generated Dart client'
type: 'feature'
created: '2026-12-06'
status: 'in-progress'
baseline_revision: 'd9e27ba6bd35a4b4ffe19fa57d407891c8d15d5a'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/docs/adr/0029-openapi-contract-and-generated-dart-client.md', '{project-root}/docs/adr/0037-problem-json-error-codes.md', '{project-root}/backend/CLAUDE.md']
warnings: ['oversized']
deferred: []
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

## Design Notes

Story 1-4 implements the handlers; until then the router cannot serve the catalogue paths without fake stubs. The `x-simian-pending` marker keeps AC-4's equality honest: the test fails if a pending op appears in the router (1-4 must drop the marker) and fails if any non-pending op is missing. Categories are two levels (`Category.children: [Subcategory]`), matching FR-11's top level plus subcategories. `price_eur_minor` is the price to pay; `original_price_eur_minor` and `discount_percentage` are set only when discounted, so the client never computes money.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test -p simian-api --test contract_routes` -- expected: pass
- `cd mobile/packages/simian_api && ./tool/generate.sh && git status --porcelain .` -- expected: no changes after commit
- `cd mobile/packages/simian_api && dart test` -- expected: pass
