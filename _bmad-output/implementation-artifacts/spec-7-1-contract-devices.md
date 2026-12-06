---
title: 'Contract for POST /me/devices and /me/devices/unregister'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '6234b04c748d5c0bec490d1a5e2f13a608e496f0'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/mobile/CLAUDE.md'
warnings: []
deferred:
  - summary: >-
      The Dart device tests check generated source text; no test calls registerDevice/unregisterDevice through a stub Dio adapter.
    evidence: |-
      Verification-gap layer: a wire-level regression (body shape, 204 handling) would pass. Story 4-1 accepted the same pattern; config_contract_test.dart has a _StubAdapter to copy. Deferred for run budget; story 7-3 or a contract cleanup should add it.
    location: >-
      mobile/packages/simian_api/test/contract_devices_test.dart
    severity: medium
  - summary: >-
      Register reassigns a token held by another user without proof the caller owns the install.
    evidence: |-
      AD-18 mandates reassignment. A caller with a stolen FCM token gets that install's pushes; Veronel (Security & Compliance) should confirm the accepted risk at 7-2.
    location: >-
      backend/openapi/simian.yaml (/me/devices)
    severity: low
  - summary: >-
      backend/CLAUDE.md, mobile/CLAUDE.md and AGENTS.md do not list the device ops, the contract_devices test or the new ignored test file.
    evidence: |-
      Agent-context files; Aglaia (Knowledge Keeper) updates them after merge.
    severity: low
---

<intent-contract>

## Intent

**Problem:** The contract has no device operations, so story 7-2 (server) and 7-3 / 4-5 (mobile registration and sign-out unregister) have nothing to agree on.

**Approach:** Add `POST /me/devices` and `POST /me/devices/unregister` to `backend/openapi/simian.yaml`, each taking a `DeviceToken` JSON body `{token}` and answering 204, secured like `/me` and marked `x-simian-pending: 7-2-push-backend`; then regenerate the Dart client.

## Boundaries & Constraints

**Always:** Contract-first (C-3, C-B3): the YAML is the only hand edit; `mobile/packages/simian_api/lib`, `doc`, `README.md` and `.openapi-generator/FILES` come only from `tool/generate.sh` (C-M3). Token only in the JSON request body (AD-11, C-9). Both ops: `security: [{bearerAuth: [], appCheck: []}]`, 400 `ValidationFailed`, 401 `Unauthenticated`, 429 `RateLimited`, 500, 503. OpenAPI stays 3.0.3.

**Never:** No path, query or header parameter on either op (token never in URL). No user id or token in any response body. No server routes, handlers, migration or store module (story 7-2). No change to existing operations. No network download of the generator jar when a checksum-verified cached copy exists.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Register | `POST /me/devices` `{"token":"…"}` | 204, token tied to caller (reassigned if held by another user) | — |
| Unregister | `POST /me/devices/unregister` `{"token":"…"}` | 204, token removed if held by caller; also 204 when unknown or not the caller's | — |
| Missing/empty token, extra member | body `{}` / `{"token":""}` | 400 problem `validation_failed` | client does not retry |
| Not signed in | either op without valid ID token / App Check | 401 `unauthenticated` / `integrity_required` | as `/me` |
| Throttled | either op | 429 `rate_limited` + `Retry-After` | client waits |

</intent-contract>

## Code Map

- `backend/openapi/simian.yaml` -- contract; `/me` (l.140-210) is the pattern to copy for security and responses; `components.schemas` gets `DeviceToken`; shared responses `ValidationFailed`, `Unauthenticated`, `RateLimited`, `Internal`, `Unavailable` already exist.
- `backend/crates/api/tests/contract_identity.rs` -- `contract()`/`resolve()` helpers to copy; `ac1_auth_schemes_apply_only_to_me_not_globally` (l.197) treats only `/me` as non-public and must be widened to `/me/…` paths, otherwise it fails on the new ops.
- `backend/crates/api/tests/contract_routes.rs` -- pending ops must be absent from `ROUTES` and 404; passes unchanged with the marker.
- `backend/crates/api/tests/contract_catalogue.rs` -- contract-wide checks; must stay green.
- `mobile/packages/simian_api/tool/generate.sh` -- regenerates; cached jar in `../story__2-1-contract-config/mobile/packages/simian_api/tool/.cache/` (copy into ignored `tool/.cache/`; script verifies checksum).
- `mobile/packages/simian_api/.openapi-generator-ignore` -- new hand-written test must be listed.
- `mobile/packages/simian_api/test/contract_identity_test.dart` -- source-text pattern for checking generated `DefaultApi` methods.

## Tasks & Acceptance

**Execution:**
- `backend/crates/api/tests/contract_devices.rs` -- new, written first: AC-1..AC-3 on the YAML -- C-2, T-1.
- `backend/crates/api/tests/contract_identity.rs` -- widen the public-ops check to treat `/me` and `/me/*` as authenticated -- keeps 4-1 test valid.
- `mobile/packages/simian_api/test/contract_devices_test.dart` -- new, written first: `DeviceToken` round-trip; `registerDevice`/`unregisterDevice` are POST to the fixed paths with a `DeviceToken` body, name both auth schemes, and take no `token` URL parameter -- T-1.
- `mobile/packages/simian_api/.openapi-generator-ignore` -- add the new test.
- `backend/openapi/simian.yaml` -- add `DeviceToken` schema and both paths.
- `mobile/packages/simian_api/` -- run `tool/generate.sh`; commit generated output.

**Acceptance Criteria:**
- AC-1: Given the contract, when `/me/devices` and `/me/devices/unregister` are read, then each has exactly one op, `post`, whose `requestBody` is required `application/json` `DeviceToken`, and whose `parameters` (op and path level) are absent or empty, and no path key contains `{` or `token`.
- AC-2: Given `DeviceToken`, when read, then it is an object with required string `token` (`minLength: 1`, `maxLength: 4096`) and `additionalProperties: false`, and no other property.
- AC-3: Given either op, when its security and responses are read, then security is `[{bearerAuth, appCheck}]`, it answers 204 with no content, 400 `ValidationFailed`, 401 `Unauthenticated`, 429 `RateLimited`, and carries `x-simian-pending: 7-2-push-backend`.
- AC-4: Given the regenerated client, when `dart test` runs, then the manifest check and the device tests pass.

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 23 findings — high 0, medium 2, low 12, false 4, maybe-false 0 (5 duplicates of the medium/low rows below share their verdict)
- findings:
  - `medium` `patch` Blind: contract_identity skips /me/* with no converse check — added an else branch requiring `[{bearerAuth, appCheck}]` on /me and every /me/* op.
  - `low` `defer` Blind: register reassignment lets a stolen token be taken over — AD-18 mandates it; logged for Veronel at 7-2.
  - `low` `reject` Blind: no-leak response test checks only top-level Problem properties — Problem is flat and has no token/user fields; recursion adds complexity for no reachable case.
  - `medium` `defer` Blind: Dart tests read source text, not a stub adapter — see VG row; deferred (budget), 4-1 precedent.
  - `low` `reject` Blind: op() finds methods by `> name(` — generator pinned at 7.17.0; same helper as 4-1.
  - `low` `patch` Blind: `throwsA(anything)` — now `isA<DeserializationError>()`. Client length checks: rejected, server validates (7-2).
  - `low` `patch` Blind: header claimed AC-4 — header now says AC-1..AC-3, AC-4 is the suite passing.
  - `low` `reject` Blind: 400 fields not described — shared ValidationFailed already defines `fields`; server detail is 7-2.
  - `low` `reject` Blind: idempotent re-register not stated — "ties the token to the caller" is idempotent by meaning; schema choices belong to 7-2.
  - `low` `defer` Blind: AGENTS.md/CLAUDE.md not updated — agent-context files.
  - `medium` `patch` Edge: /me/* skipped without auth check — same root cause as first row; same patch.
  - `false` `reject` Edge: comment claims /me/* treated as authenticated — true after the patch.
  - `low` `reject` Edge: no-leak test panics on schema without properties — no such response schema exists; a panic is a loud failure.
  - `false` `reject` Edge: $ref cycle hangs resolve() — contract has no cycles; helper from 1-3.
  - `low` `patch` Edge: throwsA(anything) — same patch as above.
  - `low` `reject` Edge: substring(-1) if `}) async` missing — loud failure on a pinned generator.
  - `low` `reject` Edge: `!` on regex match — loud failure on a pinned generator.
  - `false` `reject` Edge: client may send empty/oversized token — the contract returns 400; client guard belongs to 7-3.
  - `medium` `defer` VG: no stub-adapter call test for both ops — deferred (frontmatter), budget-limited round.
  - `medium` `patch` VG: /me/* sub-paths not checked for security — same patch as first row.
  - `low` `defer` VG other: mobile/CLAUDE.md ignore list — agent-context file.
  - `low` `patch` VG other: throwsA(anything) — same patch.
  - `false` `reject` Intent: tests outside touches and spec ACs beyond epic — contract tests live in backend/crates/api/tests as in 4-1; ACs follow AD-11/AD-18 and the 4-1 /me pattern; generated files came from generate.sh (idempotent re-run verified).

## Design Notes

Ops `registerDevice` and `unregisterDevice`. Unregister is a `POST` with a body (not `DELETE /me/devices/{token}`) so the token never enters a URL or route log. Unregister answers 204 also for unknown tokens or tokens held by another user: sign-out unregister is best effort and the answer must not reveal who holds a token. No `platform` field: an FCM token is platform-neutral and the sender (7-2) does not need it.

## Verification

**Commands:**
- `cargo test -p simian-api --test contract_devices --test contract_identity --test contract_routes --test contract_catalogue --test contract_config` (from `backend/`) -- expected: pass.
- `cargo fmt --all --check` (from `backend/`) -- expected: clean.
- `dart test` (from `mobile/packages/simian_api/`) -- expected: pass.
- `bash tool/generate.sh && git status --porcelain .` (after commit) -- expected: empty.

## Auto Run Result

Status: done

- **Change:** `POST /me/devices` (`registerDevice`) and `POST /me/devices/unregister` (`unregisterDevice`) added to the contract, each taking a required `DeviceToken` JSON body (`token`, 1–4096 chars, no other members), answering 204, secured by `bearerAuth` + `appCheck`, with 400/401/429/500/503, and marked `x-simian-pending: 7-2-push-backend`. No URL parameters on either op (AD-11). Dart client regenerated with `tool/generate.sh`.
- **Files:** `backend/openapi/simian.yaml` (contract); `backend/crates/api/tests/contract_devices.rs` (AC-1..AC-3); `backend/crates/api/tests/contract_identity.rs` (/me and /me/* must be authenticated, others public); `mobile/packages/simian_api/test/contract_devices_test.dart` + `.openapi-generator-ignore`; generated `lib/`, `doc/`, `README.md`, `.openapi-generator/FILES`.
- **Review:** 3 patch entries applied (1 medium, 2 low); 3 entries deferred (frontmatter); rejected findings and reasons in the triage log.
- **Follow-up review recommended:** false (one medium patched, no high).
- **Verification:** `cargo test -p simian-api --test contract_devices --test contract_identity --test contract_routes --test contract_catalogue --test contract_config` passes (4, 8, 5, 12, 8); `cargo fmt --all --check` clean; `dart test` passes (37); re-running `tool/generate.sh` left the client unchanged.
- **Residual risks:** no gate runs these tests; the client's wire behaviour for the two ops is checked only by source text (deferred).
