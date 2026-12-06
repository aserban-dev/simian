---
title: 'Contract for public GET /credits, with regenerated Dart client'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '9d60a94de24a851eea14fc20f3e1cdc420e6f776'
review_loop_iteration: 0
followup_review_recommended: true
context: ['{project-root}/docs/adr/0029-openapi-contract-and-generated-dart-client.md', '{project-root}/docs/adr/0037-problem-json-error-codes.md']
warnings: []
deferred:
  - summary: >-
      The credits contract states no value bounds or ordering (minLength on source, license, creator_name and source_url; https-only source_url; page size; stable item order).
    evidence: |-
      The C-7 "never empty" rule and the keyset order exist only in descriptions. Story 10-2 sets the server behaviour and adds response validation, as story 1-3 deferred catalogue bounds to 1-4.
    location: >-
      backend/openapi/simian.yaml (CreditItem, CreditSource, /credits)
    severity: medium
  - summary: >-
      No gate or CI job runs the cargo contract tests or the simian_api dart tests, and nothing checks the committed client against the YAML.
    evidence: |-
      The sdlc-commands block runs only the orchestrator and web tests; ci.yml has no cargo or dart job. The missed contract_catalogue failure in this story shows the cost. Adding them is an owner action (ADR 0021, 0023).
    location: >-
      AGENTS.md sdlc-commands block; .github/workflows/ci.yml
    severity: medium
  - summary: >-
      The listCredits client test only checks the method signature, not the request the client sends.
    evidence: |-
      A stub HttpClientAdapter test asserting GET /credits with the cursor query key belongs with story 10-3, the first caller; the generated code is pinned and checked by contract_generation_test.
    location: >-
      mobile/packages/simian_api/test/contract_round_trip_test.dart
    severity: low
---

<intent-contract>

## Intent

**Problem:** Story 10-2 (server) and 10-3 (Photo credits screen) need a shared contract for public `GET /credits` (FR-52.AC-1, FR-8.AC-4, C-3).

**Approach:** Add `GET /credits` to `backend/openapi/simian.yaml`, marked `x-simian-pending: 10-2-credits-api`, returning a cursor page of image credits plus the distinct sources with their licences; regenerate `mobile/packages/simian_api/` with `tool/generate.sh`; extend the package round-trip test.

## Boundaries & Constraints

**Always:** public (`security: []`); keyset pagination with optional opaque `cursor` query param and `next_cursor` null on the last page (AD-10, like `ProductPage`); `items` holds the page; fields `snake_case`; missing creator is `null`, never `""` (C-7); errors reuse the shared problem+json responses (`ValidationFailed` for a bad cursor, `RateLimited`, `Internal`, `Unavailable`). Fields map to the `product_images` columns of FR-60.AC-4 (`source`, `license`, `creator_name`, `source_url`). Client is regenerated, never hand-edited (C-M3).

**Never:** a handler, store query or stub in the router (story 10-2); app screens (10-3); a `lang` parameter (credits are not translated text).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Last page, unknown creator | `CreditPage` JSON with `next_cursor: null`, an item with `creator_name: null` | Decodes to Dart nulls; re-encodes identical JSON | No error expected |
| Middle page | `next_cursor: "abc"`, two sources, one item | Round-trips unchanged | No error expected |
| Route drift | `/credits` pending and absent from `ROUTES` | `contract_routes` passes; fails if 10-2 serves it without dropping the marker | Test failure |

</intent-contract>

## Code Map

- `backend/openapi/simian.yaml` -- contract; copy the `/products` operation shape (cursor param, shared responses, `x-simian-pending`).
- `backend/crates/api/tests/contract_routes.rs` -- already asserts pending ops are absent from `ROUTES` and 404 from the router; no change needed.
- `mobile/packages/simian_api/tool/generate.sh` -- pinned generator (java 21 present); regenerates `lib/`, `doc/`, README, `.openapi-generator/FILES`.
- `mobile/packages/simian_api/test/contract_round_trip_test.dart` -- hand-written, kept by `.openapi-generator-ignore`; add the AC-1 tests here (`decode`/`roundTrip` helpers).

## Tasks & Acceptance

**Execution:**
- `backend/openapi/simian.yaml` -- add `/credits` GET (`operationId: listCredits`, tag-less like the others) and schemas `CreditSource {source, license}`, `CreditItem {source, license, creator_name nullable, source_url}`, `CreditPage {sources, items, next_cursor nullable}`.
- `mobile/packages/simian_api/` -- run `tool/generate.sh`; commit the generated output.
- `mobile/packages/simian_api/test/contract_round_trip_test.dart` -- add `10-1 AC-1` tests for the I/O matrix rows and that `DefaultApi.listCredits` accepts `cursor`.

**Acceptance Criteria:**
- Given the YAML, when parsed, then `GET /credits` is public, takes an optional `cursor`, and its 200 body is `CreditPage` with sources+licence, items with creator and `source_url`, and `next_cursor` (AC-1).
- Given the generated client, when a `CreditPage` JSON is decoded and re-encoded, then nulls and values round-trip (AC-1).
- Given the router, when `contract_routes` runs, then it passes with `/credits` pending.

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- Scope note: the review diff left out generated client files other than `default_api.dart` (C-M3). The orchestrating session applied the patches itself instead of re-engaging the step-03 subagent, to stay within the run's USD budget.
- verdicts: 25 findings — high 0, medium 4, low 11, false 10, maybe-false 0
- findings:
  - `[low]` `[defer]` Blind: item and source order are not stated — grouped into the bounds/ordering deferral (10-2 sets the keyset order).
  - `[false]` `[reject]` Blind: CreditItem has no image or product id — FR-52.AC-1 asks only for the creator and a source-page link, and the screen shows no images.
  - `[low]` `[defer]` Blind: source_url is not constrained to https — grouped into the bounds deferral; 10-3 opens it externally.
  - `[low]` `[defer]` Blind: "never empty" is prose only (no minLength) — grouped into the bounds deferral.
  - `[low]` `[reject]` Blind: CreditItem.source/license have no description — cosmetic doc text; the CreditSource descriptions and the CreditPage.sources description cover the meaning.
  - `[low]` `[defer]` Blind: page size and stale cursor are not documented — grouped into the bounds deferral; a bad cursor maps to the declared 400.
  - `[low]` `[defer]` Blind: the listCredits test only checks compilation — deferred to 10-3 (first caller).
  - `[false]` `[reject]` Blind: no empty-page test — built_value lists that are empty round-trip already, and the existing CategoryList test covers empty `children`.
  - `[false]` `[reject]` Blind: bad payloads are not rejected — the AC is the contract shape; decode strictness is generator behaviour, not this story's.
  - `[false]` `[reject]` Blind: no client check of the C-7 empty creator — the client cannot enforce a server rule; same root as the bounds deferral.
  - `[low]` `[defer]` Edge: creator_name accepts "" — grouped into the bounds deferral.
  - `[low]` `[defer]` Edge: source_url scheme is unchecked — grouped into the bounds deferral.
  - `[low]` `[defer]` Edge: source/license/source_url may be empty — grouped into the bounds deferral.
  - `[low]` `[reject]` Edge: the cursor has no length bound — the catalogue `cursor` has none either; 10-2 validates it (400).
  - `[false]` `[reject]` Edge: the response size is unbounded — `sources` holds the distinct source/licence pairs, a handful by FR-62.AC-1; the page size is a server concern.
  - `[false]` `[reject]` Edge: an item's pair could be missing from `sources` — `sources` is by definition every distinct pair (CreditPage.sources description).
  - `[false]` `[reject]` Edge: no empty-page test — same as the Blind row.
  - `[false]` `[reject]` Edge: an absent creator_name key goes unverified — it is required in the YAML, and decoding strictness is generator behaviour.
  - `[false]` `[reject]` Edge (claim): C-7 is in the description only — same root as the bounds deferral; no contract violation in this diff.
  - `[medium]` `[patch]` VerGap: `contract_catalogue` `ac1_images_are_cdn_paths_not_urls` fails on `CreditItem.source_url` — the rule now exempts exactly that attribution link (FR-52.AC-1, FR-60.AC-4), with a comment; 12/12 pass.
  - `[medium]` `[patch]` VerGap: no YAML-level check of `/credits` — added `backend/crates/api/tests/contract_credits.rs` (2 tests: public, cursor only, CreditPage 200, errors, required and nullable fields).
  - `[low]` `[defer]` VerGap: the client request test is compile-only — same as the Blind row.
  - `[medium]` `[defer]` VerGap: no gate or CI runs these tests — owner action.
  - `[medium]` `[patch]` VerGap (other): `cargo test --workspace` was red — same root as the contract_catalogue row, fixed by the same patch.
  - `[false]` `[reject]` Intent (descriptive): the diff implements reading A2+A1/B1/C2, recorded in Design Notes; there is no runtime surface until 10-2, which the intent places there. No defect is claimed.

## Design Notes

`sources` is the full list of distinct (`source`, `license`) pairs, repeated on every page (a handful of rows), so the screen can show each source with its licence without loading every page; `items` is the paginated per-image list of creators with source-page links, one per image. Licence stays on the item too, since licences are per image (FR-60.AC-4).

## Verification

**Commands:**
- `cd backend && SQLX_OFFLINE=true cargo test -p simian-api --test contract_routes` -- expected: pass
- `cd mobile/packages/simian_api && ./tool/generate.sh && git status --porcelain .` -- expected: clean after commit
- `cd mobile/packages/simian_api && dart test` -- expected: pass

## Auto Run Result

Status: done

- **Change:** public `GET /credits` (`listCredits`, `x-simian-pending: 10-2-credits-api`, optional `cursor`, shared problem responses) returning `CreditPage {sources: [CreditSource {source, license}], items: [CreditItem {source, license, creator_name?, source_url}], next_cursor?}`. The Dart client is regenerated, with tests for the contract and the round-trip.
- **Files:**
  - `backend/openapi/simian.yaml` -- the `/credits` operation and three schemas.
  - `backend/crates/api/tests/contract_credits.rs` -- new: 10-1 AC-1 YAML checks.
  - `backend/crates/api/tests/contract_catalogue.rs` -- the "no `_url` properties" image rule exempts `CreditItem.source_url`, the attribution link.
  - `mobile/packages/simian_api/` -- generated `CreditItem`, `CreditPage`, `CreditSource` and `DefaultApi.listCredits`, with docs, README and FILES.
  - `mobile/packages/simian_api/test/contract_round_trip_test.dart` -- 3 `10-1 AC-1` tests.
- **Review:** 25 findings. 2 entries patched (medium: the contract_catalogue regression; medium: no YAML-level credits test). 3 deferred (bounds and ordering; gate and CI; client request test). The rest are rejected, with reasons in the triage log.
- **Round 4 (rebase fix):** round 3's `rebase` conflicted because the branch still carried pre-merge copies of stories 3-1, 5-1 and 8-1, which `main` now holds as squash merges. The branch was rebuilt as `origin/main` (682970a) plus the 10-1 commit alone. Only `epic-10-context.md` and `sprint-status.yaml` conflicted; both keep `main`'s text. `simian.yaml` and the client merged cleanly, `tool/generate.sh` regenerates the client with no drift, and all nine `contract_*` Rust tests (81) and `dart test` (68) pass.
- **Follow-up review recommended:** true. Two medium entries were patched. The unverified risk is the `contract_catalogue` exemption: it narrows the AD-10/FR-18.AC-1 "images are paths, not URLs" check for one field, and no second reviewer has looked at it.
- **Verification:**
  - Passed: `cargo fmt --all --check`; `cargo clippy -p simian-api --all-targets -D warnings`.
  - Passed: `cargo test -p simian-api` with `--test contract_routes` (5/5), `--test contract_catalogue` (12/12) and `--test contract_credits` (2/2).
  - Passed: `dart test` in simian_api (19/19, including the 3 `10-1 AC-1` tests).
  - Passed: `tool/generate.sh` re-run after the last YAML change.
  - Not run: the DB-backed tests (no PostgreSQL in this session).
- **Residual risks:** no gate or CI runs these tests (owner action). The contract bounds are left to 10-2.

### Round 2 (rebase onto main)

- **Cause:** the `ci_green` round failed at `rebase`: story 2-1 (`GET /config`) merged to main and touched the same parts of `backend/openapi/simian.yaml`, the generated client and `sprint-status.yaml`.
- **Fix:** rebased onto `origin/main` (b5ab7ac). In the YAML, `/config` keeps main's responses (`200`, `429`, `500`) and `/credits` follows with its own (`200`, `400`, `429`, `500`, `503`); the diff against main is only the 70 added lines. The generated client was regenerated with `tool/generate.sh` from the merged YAML instead of merging by hand (C-M3). `sprint-status.yaml`: `epic-10: in-progress`, `10-1-contract-credits: done`.
- **Verification:** `dart test` in simian_api (28/28); `cargo test -p simian-api` with `--test contract_routes`, `--test contract_catalogue`, `--test contract_config` and `--test contract_credits` all pass; a second `tool/generate.sh` run leaves `git status` clean.

### Round 3 (QA timeout; rebase onto main after story 4-1)

- **Cause:** round 2 failed only because the `qa` step timed out (1800 s), so the `tests` step never ran. The discarded patch held other stories' bookkeeping (3-8 docs and sprint status), not this story's work. Since then story 4-1 (`/me`, contract identity) merged and touched the same YAML, generated client, `contract_catalogue.rs` and `sprint-status.yaml`.
- **Fix:** rebased onto `origin/main` (6234b04). In the YAML, `/me` (get/patch/delete) keeps main's text and `/credits` follows with its own responses. The diff against main removes no lines. In `contract_catalogue.rs`, the "no `_url` properties" check now exempts both `Me.avatar_url` (story 4-1) and `CreditItem.source_url`. The generated client was regenerated with `tool/generate.sh` instead of merging by hand (C-M3).
- **Verification:** `dart test` in simian_api (38/38); `cargo fmt --all --check`; `cargo clippy -p simian-api --all-targets -D warnings`; `cargo test -p simian-api` with `--test contract_routes`, `contract_catalogue`, `contract_config`, `contract_credits` and `contract_identity`, all passing; a second `tool/generate.sh` run leaves `git status` clean; the gate's `tests` block (orchestrator pytest 453 passed, 1 skipped; web unittest OK).
