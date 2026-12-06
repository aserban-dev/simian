---
title: 'Contract for /me and auth problem codes'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '9d60a94de24a851eea14fc20f3e1cdc420e6f776'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/mobile/CLAUDE.md'
warnings: []
deferred:
  - summary: >-
      The Lang query parameter repeats the en|es enum of the new Language schema.
    evidence: |-
      Adding a language needs two edits. Pointing Lang at Language changes the generated catalogue method signatures, so it belongs with story 1-4 or a contract cleanup.
    location: >-
      backend/openapi/simian.yaml (components.parameters.Lang)
    severity: low
  - summary: >-
      Retry-After is now required on the 429s of the public catalogue operations, which only the Cloudflare edge throttles.
    evidence: |-
      If the API never answers 429 on public routes, the header promise is harmless. Settle this when story 1-4 or 4-4 decides whether the API ever answers 429 there.
    location: >-
      backend/openapi/simian.yaml (components.responses.RateLimited)
    severity: medium (unverified)
  - summary: >-
      No gate or CI runs the contract tests, dart test, or a check that generate.sh leaves no diff.
    evidence: |-
      The sdlc-commands tests block and CI run neither cargo nor dart. Adding them is an owner action (AGENTS.md).
    severity: medium
  - summary: >-
      The generated Language and Currency enums decode unknown values to unknownDefaultOpenApi, which a client could copy into MePatch.
    evidence: |-
      The generator setting enumUnknownDefaultCase=true dates from story 1-3. UserSession (story 4-5) must not send the fallback value.
    severity: low
  - summary: >-
      backend/CLAUDE.md and mobile/CLAUDE.md do not yet mention the /me pending operations, Retry-After or the extra ignored test files.
    evidence: |-
      These are agent-context files, which Aglaia (Knowledge Keeper) updates after the merge.
    severity: low
---

<intent-contract>

## Intent

**Problem:** The contract has no identity operations or auth security schemes, so stories 4-2 (extractor), 4-5 (UserSession) and 9-1 (DELETE /me) have nothing to agree on.

**Approach:** Add `GET|PATCH|DELETE /me`, the `bearerAuth` and `appCheck` security schemes, a 401 `Unauthenticated` response naming both auth codes, and a `Retry-After` header on the shared 429 response to `backend/openapi/simian.yaml` (all three ops `x-simian-pending`), then regenerate the Dart client.

## Boundaries & Constraints

**Always:** Contract-first (C-3, C-B3): YAML is the only hand edit; `mobile/packages/simian_api/lib`, `doc` and `.openapi-generator/FILES` come only from `tool/generate.sh` (C-M3). Each `/me` operation has `security: [{bearerAuth: [], appCheck: []}]`. Profile fields are only NFR-P1 data. Missing provider values are nullable (C-7). OpenAPI stays 3.0.3.

**Never:** No Apple endpoint or Apple field (AD-20). No user id/UID in the `Me` body. No server routes or handlers (stories 4-2, 9-1). No request body on `DELETE /me`. No change to the catalogue operations other than the shared 429 header. No network download of the generator jar (reuse a checksum-verified cached copy).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Read profile | `GET /me` with both headers | 200 `Me` | — |
| Update prefs | `PATCH /me` `{language?, currency?, notifications_enabled?}` | 200 `Me` | 400 `validation_failed` |
| Delete | `DELETE /me`, no body | 204 | — |
| No/invalid ID token | any `/me` op | 401 problem `code: unauthenticated` | client refreshes token once |
| No/invalid App Check | any `/me` op | 401 problem `code: integrity_required` | client refreshes App Check once |
| Throttled | any op with 429 | problem `rate_limited` + `Retry-After` seconds header | client waits |

</intent-contract>

## Code Map

- `backend/openapi/simian.yaml` -- the contract; `components.responses.RateLimited` (shared 429), `ProblemCode` enum already has `unauthenticated`, `integrity_required`; existing ops use per-op `security: []` (no global security).
- `backend/crates/api/tests/contract_catalogue.rs` -- pattern for YAML assertion tests (`contract()`, `resolve()` helpers); copy the helpers into a new file.
- `backend/crates/api/tests/contract_routes.rs` -- pending ops must not be routed and must 404; `/me` with `x-simian-pending` passes unchanged.
- `mobile/packages/simian_api/tool/generate.sh` -- regenerates the client; jar cached at `tool/.cache/` (gitignored). A verified copy exists in `../story__1-3-contract-catalogue/mobile/packages/simian_api/tool/.cache/`.
- `mobile/packages/simian_api/test/contract_generation_test.dart` -- hand-written, kept by `.openapi-generator-ignore`; manifest check covers new generated files.
- `mobile/packages/simian_api/test/contract_round_trip_test.dart` -- round-trip pattern for new models.

## Tasks & Acceptance

**Execution:**
- `backend/crates/api/tests/contract_identity.rs` -- new, written first: asserts AC-1/AC-2 on the YAML -- C-2, T-1.
- `mobile/packages/simian_api/test/contract_identity_test.dart` -- new, written first: `Me`/`MePatch` round-trip incl. null provider fields, `DELETE /me` method exists without body, security auth names -- T-1.
- `backend/openapi/simian.yaml` -- add `securitySchemes`, `Language`, `Currency`, `Me`, `MePatch` schemas, `Unauthenticated` response, `Retry-After` header on `RateLimited`, `/me` path with three ops.
- `mobile/packages/simian_api/` -- run `tool/generate.sh` after copying the cached jar; commit generated output.

**Acceptance Criteria:**
- Given the contract, when `/me` is read, then it has `get`, `patch` (body `MePatch`: `language`, `currency`, `notifications_enabled`) and `delete` (no `requestBody`, 204), each secured by `bearerAuth` (http bearer) and `appCheck` (apiKey header `X-Firebase-AppCheck`), and no path or property mentions Apple.
- Given any `/me` operation, when its 401 is resolved, then it is a problem+json response whose description names `unauthenticated` and `integrity_required`, with an example of each code.
- Given any operation with a 429, when resolved, then it carries a required integer `Retry-After` header.
- Given the regenerated client, when `dart test` runs, then the manifest check and the identity tests pass.

## Design Notes

`Me`: required `display_name`, `email`, `avatar_url` (nullable strings, from the provider), `language` (`Language`: en|es), `currency` (`Currency`: EUR|USD|GBP, FR-30.AC-4), `notifications_enabled` (bool, FR-35). `MePatch`: same three preference fields, all optional, `minProperties: 1`. Ops are marked `x-simian-pending: 4-2-auth-extractor` (GET, PATCH) and `9-1-delete-account-api` (DELETE).

## Verification

**Commands:**
- `cargo test -p simian-api --test contract_identity --test contract_routes --test contract_catalogue` (from `backend/`) -- expected: pass.
- `dart test` (from `mobile/packages/simian_api/`) -- expected: pass.
- `bash tool/generate.sh && git status --porcelain mobile/packages/simian_api` -- expected: no diff after commit (idempotent).

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 27 findings — high 0, medium 2, low 15, false 10, maybe-false 0
- findings:
  - `low` `defer` Blind: Language enum duplicates the Lang parameter enum. Fixing it changes the catalogue client signatures, so it is deferred.
  - `low` `patch` Blind: the appCheck scheme does not say it is enforced only while integrity.enabled is on. Patched: the scheme description now says so.
  - `false` `reject` Blind: MePatch minProperties is checked by nobody. Server enforcement belongs to story 4-2, and the contract states the rule.
  - `low` `defer` Blind: unknown Language and Currency values decode to the fallback. This is the story 1-3 generator setting.
  - `low` `reject` Blind: the Retry-After test only requires seen >= 3, and minimum is 0. The test already checks every 429 it finds, and RFC 9110 allows 0.
  - `low` `patch` Blind: the Apple check matched any substring in the YAML text. Patched: it now checks path keys, schema names and property names.
  - `low` `reject` Blind: the avatar_url exemption is keyed by name. It is one explicit, commented exemption, and the field now has a description saying it is a provider URL.
  - `low` `reject` Blind: Me fields have no descriptions. This is cosmetic.
  - `low` `patch` Blind: the about:blank titles should be the status phrase (RFC 9457). Patched: both titles are now "Unauthorized".
  - `false` `reject` Blind: regeneration depends on a sibling worktree. generate.sh downloads and verifies the jar itself; the cached copy was only reused.
  - `low` `reject` Blind: the Dart DELETE test inspects source text. The generator is pinned, and a mock adapter would add a dependency.
  - `low` `reject` Blind: the Currency description is repeated on each value. This is cosmetic generator output.
  - `false` `reject` Blind: spec bookkeeping is incomplete. The review was still in progress.
  - `false` `reject` Edge: an empty MePatch() sends {}. The 400 validation_failed is the contracted outcome, and the server side is story 4-2.
  - `low` `defer` Edge: the unknownDefaultOpenApi value could be copied into a PATCH. Same as the Blind finding above.
  - `medium` `defer` Edge: edge 429s may lack Retry-After. Recorded as deferred (unverified).
  - `low` `defer` Edge: the Language enum is duplicated. Same root cause as the first Blind finding.
  - `low` `patch` Edge: the ValidationFailed description names only parameters. Patched: it now says "a parameter or the request body".
  - `low` `patch` Edge: the "apple" substring false positive. Same patch as the Blind finding.
  - `false` `reject` Edge: a $ref cycle could hang resolve(). The contract has no cycles, and the helper is the one from story 1-3.
  - `medium` `defer` VG: no gate runs the new contract tests. Wiring them in is an owner action.
  - `low` `defer` VG: nothing checks that the client matches the YAML. This gap existed before the change and is folded into the gate deferral.
  - `low` `defer` VG: backend/CLAUDE.md and mobile/CLAUDE.md are out of date. These are agent-context files, so the update goes to Aglaia (Knowledge Keeper).
  - `false` `reject` Intent: the 401 codes are distinguished only by prose and examples. AC-2 is a contract statement, the closed ProblemCode enum carries both codes, and runtime behaviour is stories 4-2 and 4-3.
  - `false` `reject` Intent: the Me fields go beyond the story. They are the NFR-P1 profile data and FR-35 notifications, recorded as assumptions.
  - `false` `reject` Intent: tests outside the touches list. Contract tests live in backend/crates/api/tests, as in story 1-3.
  - `false` `reject` Intent: no server routes (R2). The touches list and x-simian-pending exclude routes.

## Auto Run Result

Status: done

- **Change:** `GET|PATCH|DELETE /me` added to the contract and marked `x-simian-pending`: GET and PATCH on 4-2, DELETE on 9-1. Each needs both `bearerAuth` and `appCheck` (`X-Firebase-AppCheck`). There is no Apple surface. Also added: the `Me`, `MePatch`, `Language` and `Currency` schemas, a shared 401 `Unauthenticated` response with an `unauthenticated` example and an `integrity_required` example, and a required integer `Retry-After` header on the shared 429. The Dart client was regenerated.
- **Files:**
  - `backend/openapi/simian.yaml`: the contract.
  - `backend/crates/api/tests/contract_identity.rs`: AC tests on the YAML.
  - `backend/crates/api/tests/contract_catalogue.rs`: exemption for the provider `Me.avatar_url`.
  - `mobile/packages/simian_api/{lib,doc,README.md,.openapi-generator/FILES}`: regenerated.
  - `mobile/packages/simian_api/test/contract_identity_test.dart`: round-trip and client tests.
  - `.openapi-generator-ignore`: keeps the new test.
- **Review:** 5 patches applied, all low. 5 entries deferred, listed in the frontmatter. 10 findings rejected as false and 6 rejected as low, with reasons in the triage log.
- **Follow-up review recommended:** false. No high or medium finding was patched.
- **Verification:**
  - `cargo test -p simian-api --test contract_identity --test contract_routes --test contract_catalogue` passes: 4, 5 and 12 tests.
  - `cargo fmt --check` is clean.
  - `dart test` passes: 20 tests.
  - `tool/generate.sh` re-run leaves the client unchanged.
- **Residual risks:**
  - No gate runs these tests yet.
  - Public-route 429 `Retry-After` semantics are deferred.

### Round 2 (rebase onto main)

- **Cause:** story 2-1 (`GET /config`, `ClientConfig` and its schemas) merged to `main` and touched the same lines of `backend/openapi/simian.yaml`, the generator ignore list and the generated client, so the orchestrator's rebase conflicted.
- **Fix:** rebased onto `origin/main` (`7b536b9`). The YAML keeps both `/config` and `/me`; the ignore list keeps both `test/config_contract_test.dart` and `test/contract_identity_test.dart`; the Dart client was regenerated from the merged YAML with the cached, checksum-verified generator jar (no download).
- **Test change:** the AD-20 checks now look at path keys and the `Me`, `MePatch`, `Language` and `Currency` schemas only (Rust), and at generated file names, `DefaultApi`, `Me` and `MePatch` only (Dart). The contract-wide versions failed on `AuthProviders.apple`, the client kill switch from story 2-1, which is not an identity surface.
- **Verification:** `cargo test -p simian-api --test contract_identity --test contract_routes --test contract_catalogue --test contract_config` passes (8, 5, 12, 8 after the QA r1 commit); `cargo fmt --all --check` and `cargo clippy -p simian-api --tests -D warnings` are clean; `dart test` passes (33); re-running `tool/generate.sh` leaves the client unchanged.
