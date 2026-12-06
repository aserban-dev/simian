---
title: 'OpenAPI contract for public GET /config, with regenerated Dart client'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'a4f9a5c1c7d4899312338a7e531ae2d248a10a62'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/docs/adr/0040-flags-table-kill-switches-and-shared-outbound-client.md', '{project-root}/docs/adr/0029-openapi-contract-and-generated-dart-client.md', '{project-root}/backend/CLAUDE.md']
warnings: []
deferred:
  - summary: >-
      The new config_contract_test.dart and the contract_routes test are not run by the sdlc tests gate or CI.
    evidence: |-
      The sdlc-commands block lists only the orchestrator and web tests; ci.yml has no cargo or dart test job. Adding them is an owner action (AGENTS.md, ADR 0021, 0023).
    location: >-
      AGENTS.md sdlc-commands block; .github/workflows/ci.yml
    severity: medium
  - summary: >-
      The RateLimits maximums (120/30/10/10) are copied from AD-14 with no test tying them to the server's default constants.
    evidence: |-
      The governor defaults do not exist yet; story 2-2 (AC-4, limit keys only lower limits) should add a test comparing its defaults with the schema maximums.
    location: >-
      backend/openapi/simian.yaml RateLimits
    severity: low
---

<intent-contract>

## Intent

**Problem:** The client kill-switch and limit keys of AD-15 have no contract, so story 2-2 (server `GET /config`) and 2-6 (mobile `IntegrationGate`) have nothing shared to build against.

**Approach:** Add a public `GET /config` operation (`x-simian-pending: 2-2-flags-config`) to `backend/openapi/simian.yaml` returning a `ClientConfig` schema whose JSON paths are exactly the AD-15 client keys plus the `ratelimit.*` limit keys, then regenerate `mobile/packages/simian_api/` with the existing `tool/generate.sh`.

## Boundaries & Constraints

**Always:** each dotted flag key is the JSON path of a boolean (`auth.enabled` → `{"auth":{"enabled":…}}`, `reviews.write_enabled` → `{"reviews":{"write_enabled":…}}`); every key is `required` and non-nullable (the server always resolves a value, C-7); limit keys are `integer` with `minimum: 1` and `maximum` equal to the AD-14 default (limits can only be lowered); the operation has `security: []` and problem+json `429`/`500` responses like the other public reads; snake_case JSON; the client is regenerated only by `tool/generate.sh` (C-M3).

**Never:** server handler, flags table, migrations or seed CLI (story 2-2); `systems.<system>.*` server keys in the response (server family, AD-15); mobile gate or caching (story 2-6); hand edits under `lib/` or `doc/`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Full config | `/config` JSON with every key | Decodes to `ClientConfig`; re-encoded JSON's dotted leaf paths equal the AD-15 client set plus the four `ratelimit.*` keys | No error expected |
| Key missing | JSON lacking `tips` | Decoding throws (required field) | Test expects an error |

</intent-contract>

## Code Map

- `backend/openapi/simian.yaml` -- contract; public ops pattern at `/categories` (lines 31-53: `security: []`, `x-simian-pending`, shared `components/responses`). Add path `/config` and schemas.
- `backend/crates/api/tests/contract_routes.rs` -- read-only: treats `x-simian-pending` ops as not routed (`ac4_pending_operations_are_not_routed`, `ac4_pending_and_unknown_paths_are_404_from_the_router`), so the route test passes unchanged.
- `mobile/packages/simian_api/tool/generate.sh` -- pinned openapi-generator 7.17.0 `dart-dio` + build_runner; wipes `lib`/`doc` first.
- `mobile/packages/simian_api/.openapi-generator-ignore` -- lists hand-written tests; add the new test file.
- `mobile/packages/simian_api/test/contract_round_trip_test.dart` -- `decode<T>`/`encode<T>` helper style to copy.
- `docs/adr/0040` §2 and spine AD-14 -- key family and default limits (120/min, burst 30, orders 10/min, reviews 10/min).

## Tasks & Acceptance

**Execution:**
- `backend/openapi/simian.yaml` -- add `GET /config` (`operationId: getConfig`, tag-free like the others) returning `ClientConfig`; schemas `ClientConfig {auth, maps, push, tips, reviews, images, integrity, ratelimit}`, `AuthConfig {enabled, providers}`, `AuthProviders {google, facebook, apple}`, `FeatureSwitch {enabled}` (shared by maps/push/tips/images/integrity), `ReviewsConfig {write_enabled}`, `RateLimits {user_per_minute ≤120, user_burst ≤30, orders_per_minute ≤10, reviews_per_minute ≤10}`.
- `mobile/packages/simian_api/test/config_contract_test.dart` + `.openapi-generator-ignore` -- 2-1 AC-1 tests from the I/O matrix; reference `DefaultApi.getConfig` so a missing operation fails compilation.
- `mobile/packages/simian_api/` -- run `tool/generate.sh`; commit generated output.

**Acceptance Criteria:**
- Given the YAML, when `contract_routes` runs, then it passes with `/config` pending (AC-2).
- Given a full `/config` body, when decoded by the generated client and re-encoded, then its key paths equal the AD-15 client family plus the limit keys (AC-1).
- Given the generator script, when re-run, then `git status` on `mobile/packages/simian_api/` is clean, and the manifest lists the `/config` models and `getConfig` (AC-3).

## Spec Change Log

- 2026-12-06 (round 2, review CL-1/CL-2/CL-3, T-1): the generator-stability criterion was a second AC-2; renumbered AC-3. Tests now carry the story id: Rust `story_2_1_ac1_*`/`story_2_1_ac2_*` in `backend/crates/api/tests/contract_config.rs` (AC-2: `/config` is `x-simian-pending: 2-2-flags-config`, absent from `ROUTES`, 404 from the router); Dart `group('story 2-1')` in `config_contract_test.dart` with two AC-3 tests (manifest lists the six models and docs; `DefaultApi` has `getConfig` on `/config`). QA round 2: those two are named `AC-2 AC-3 …` because epics.md AC-2 ("the Dart client is regenerated") is the criterion spec AC-3 was split from, so they trace against both.

## Review Triage Log

### 2026-12-06 — Review pass
- Scope note: the review diff left out generated model and doc files (C-M3); the generated `default_api.dart` and `.openapi-generator/FILES` were included. The single patch was applied by the orchestrating session, not the step-03 subagent, to stay within the run's USD budget.
- verdicts: 23 findings — high 0, medium 1, low 13, false 9, maybe-false 0
- findings:
  - `[low]` `[reject]` Blind: `/config` lacks 503 — AD-15 serves flags from the in-memory copy reloaded every 60 s; a failed reload keeps old values, so 503 is not a defined outcome. 2-2 can add it with its handler.
  - `[low]` `[reject]` Blind: the `ratelimit.*` subkey names are invented and unrecorded — recorded in Design Notes and as a run assumption; no planning doc names them.
  - `[low]` `[defer]` Blind: maximums not tied to backend defaults — the defaults do not exist yet; deferred to 2-2.
  - `[false]` `[reject]` Blind: bounds not enforced by the client — enforcement is story 2-2 AC-4 (server); the contract states the bounds.
  - `[low]` `[patch]` Blind: negative tests use `throwsA(anything)` — now `throwsA(isA<DeserializationError>())`; 4/4 pass.
  - `[low]` `[reject]` Blind: no present-but-null test — built_value rejects null for non-nullable fields on the same path; negligible.
  - `[low]` `[reject]` Blind: no `additionalProperties: false` — dart-dio ignores it; extra server keys are 2-2's concern and the client drops them.
  - `[low]` `[reject]` Blind: no caching headers — AD-15 fixes the client TTL at 5 min; no header contract is needed.
  - `[low]` `[reject]` Blind: shared `FeatureSwitch` has no per-key description — OpenAPI 3.0.3 ignores `$ref` siblings; semantics are in ADR 0040.
  - `[false]` `[reject]` Blind: test does not check the call is public — `security: []` generates `'secure': []` (no credentials), visible in `default_api.dart`.
  - `[false]` `[reject]` Blind: diff omits generated code — regeneration re-run leaves the tree unchanged and tests exercise the generated fields.
  - `[low]` `[reject]` Edge: 200 with null body gives null data — generator behaviour shared by every operation (C-M3).
  - `[false]` `[reject]` Edge: limits not clamped client-side — same as the bounds row; server side, 2-2 AC-4.
  - `[low]` `[patch]` Edge: `throwsA(anything)` — same root cause as the Blind row; patched.
  - `[low]` `[reject]` Edge: a new optional property would not fail the key-set test — any schema change is a story that edits this test.
  - `[false]` `[reject]` Edge: undocumented 404 before 2-2 — pending ops are unserved by design (as in 1-3); 2-6 falls back to flavor defaults when nothing is cached (AD-15).
  - `[medium]` `[defer]` VerGap: tests not run by gate or CI — owner action, deferred.
  - `[low]` `[reject]` VerGap other: bounds not enforced at runtime — server-side in 2-2 AC-4.
  - `[false]` `[reject]` Intent: AC-1 runtime vs contract — the story title, touches and 2-2 make this a contract story.
  - `[false]` `[reject]` Intent: "the route test" — the existing `contract_routes` test; it passes (5/5).
  - `[false]` `[reject]` Intent: nested vs flat wire shape — chosen per AGENTS.md "simplest option, recorded as assumption"; Design Notes.
  - `[false]` `[reject]` Intent: limit-key names and exclusion of `systems.<system>.rate` — recorded as assumption; `systems.*` is the server family (AD-15).
  - `[false]` `[reject]` Intent: forced-false semantics only documented — belongs to 2-2 AC-3.

## Design Notes

Nested objects rather than literal dotted property names: the dotted flag key is the JSON path, which keeps generated Dart names readable (`config.auth.providers.apple`) while the key family stays one-to-one. Limit keys exposed are the `ratelimit.*` ones the client may need to pace itself; `systems.<system>.rate` is server-only.

## Verification

**Commands:**
- `cd backend && cargo test -p simian-api --test contract_routes` -- expected: pass
- `cd mobile/packages/simian_api && ./tool/generate.sh && git status --porcelain .` -- expected: only intended changes, stable on re-run
- `cd mobile/packages/simian_api && dart test` -- expected: pass

## Auto Run Result

Status: done

- **Change:** public `GET /config` (`getConfig`, `security: []`, 429/500 problem+json, `x-simian-pending: 2-2-flags-config`) returning `ClientConfig`, whose nested JSON paths are the AD-15 client keys plus four `ratelimit.*` keys bounded 1..AD-14 default. Dart client regenerated with `tool/generate.sh`; new AC-1 tests.
- **Files:** `backend/openapi/simian.yaml` (operation and six schemas); `mobile/packages/simian_api/test/config_contract_test.dart` (4 AC-1 tests); `.openapi-generator-ignore` (keeps the test); generated `lib/`, `doc/`, `README.md`, `.openapi-generator/FILES`.
- **Review:** 1 patched (low: exact `DeserializationError` in negative tests), 2 deferred (tests not in gate/CI; maximums vs future server defaults), 20 rejected with reasons in the triage log.
- **Follow-up review recommended:** false (patched: 0 high, 0 medium, 1 low).
- **Verification:** `cargo test -p simian-api --test contract_routes` 5/5; `dart test` in simian_api 20/20; `dart analyze test` clean; re-running `generate.sh` left the diff byte-identical.
- **Round 2:** test names trace 2-1 AC-1/AC-2/AC-3; `contract_config` 8/8, `contract_routes` 5/5, `dart test` 25/25, `dart analyze test` clean, `generate.sh` re-run left the package unchanged.
- **Residual risks:** the `ratelimit.*` subkey names and the nested wire shape are this story's assumptions that 2-2 and 2-6 must follow; none of the new tests run in the gate or CI (owner action).
