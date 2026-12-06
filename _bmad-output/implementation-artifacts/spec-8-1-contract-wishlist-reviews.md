---
title: 'Contract for wishlist, reviews list, submit, report'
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
      No gate or CI runs the new Rust contract tests or dart test, and nothing checks that the committed client matches the YAML.
    evidence: |-
      The sdlc-commands tests block runs only the orchestrator and web tests (AGENTS.md). Adding cargo and dart commands is an owner action on a protected path.
    severity: medium
  - summary: >-
      Review text rules are not pinned in the contract: what counts as a character for the 1,000 limit, whether a blank comment is trimmed, and whether a user may report their own review.
    evidence: |-
      ReviewInput has minLength 1 and maxLength 1000 only. Story 8-4 (domain review validation) decides; if it rejects blanks or self-reports, the descriptions here should say so.
    location: >-
      backend/openapi/simian.yaml (ReviewInput, reportReview)
    severity: low
---

<intent-contract>

## Intent

**Problem:** Stories 8-2 (wishlist API), 8-4 (reviews API) and 8-5 (mobile reviews) have no contract to agree on: the YAML has no wishlist or review operations.

**Approach:** Add the wishlist operations under `/me/wishlist`, the public review list, the caller's own review (read and upsert) and the report operation to `backend/openapi/simian.yaml`, all marked `x-simian-pending` (wishlist: `8-2-wishlist-api`; reviews: `8-4-reviews-api`), then regenerate the Dart client.

## Boundaries & Constraints

**Always:** Contract-first (C-3, C-B3): the YAML is the only hand edit; `mobile/packages/simian_api/lib`, `doc`, `README.md` and `.openapi-generator/FILES` come only from `tool/generate.sh` (C-M3). Every new authenticated op has `security: [{bearerAuth: [], appCheck: []}]` and responses 401 `Unauthenticated` and 429 `RateLimited`; every error response is a problem+json `$ref` to the shared responses. The public review list has `security: []`. Missing values are `null` (C-7). Review payloads carry `reviewer_label` and `reviewer_key`, never a user id, email, avatar or full name (NFR-P1, AD-18). OpenAPI stays 3.0.3. Paging is an opaque `cursor` with `next_cursor` (null on the last page), as `ProductPage`.

**Never:** No server routes, handlers, migrations or mobile app code (stories 8-2, 8-4, 8-5). No new `ProblemCode` value. No offset/page parameter. No change to existing operations or schemas.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| List wishlist | `GET /me/wishlist?lang=` | 200 `WishlistList {items: [ProductSummary]}` newest saved first | 401, 429 |
| Is saved? | `GET /me/wishlist/{product_id}` | 204 when saved | 404 `not_found` when not saved |
| Save | `PUT /me/wishlist/{product_id}` (twice) | 204 both times, one entry | 404 unknown product |
| Remove | `DELETE /me/wishlist/{product_id}` | 204, also when not saved | — |
| Read reviews | `GET /products/{id}/reviews?cursor=` no auth | 200 `ReviewPage {items: [Review], next_cursor}` newest first | 400 bad cursor, 404 unknown product |
| Own review | `GET /products/{id}/reviews/mine` | 200 `Review` | 404 when none |
| Submit/edit | `PUT /products/{id}/reviews/mine` `ReviewInput {rating, comment}` | 200 `Review` (second PUT edits) | 400 `validation_failed` (rating ∉ 1–5, comment > 1,000, word list); 503 `unavailable` when `reviews.write_enabled` is off |
| Report | `POST /reviews/{id}/report`, no body (repeat allowed) | 204 | 404 unknown review |

</intent-contract>

## Code Map

- `backend/openapi/simian.yaml` -- the contract; reuse `components.responses.*` (`ValidationFailed`, `NotFound`, `Unauthenticated`, `RateLimited`, `Internal`, `Unavailable`), `parameters.Lang`, `schemas.ProductSummary`; `/me` ops show the secured-op pattern, `/products` the cursor pattern.
- `backend/crates/api/tests/contract_identity.rs` -- copy its `contract()`/`resolve()` helpers into the new test file. Its test `ac1_auth_schemes_apply_only_to_me_not_globally` asserts only `/me` is secured: widen it to the set of secured paths (`/me`, `/me/wishlist`, `/me/wishlist/{product_id}`, `/products/{id}/reviews/mine`, `/reviews/{id}/report`) and keep "every other op is public".
- `backend/crates/api/tests/contract_catalogue.rs` -- `ac2_every_error_response_is_problem_json`, URL/money checks run over all schemas and must keep passing.
- `backend/crates/api/tests/contract_routes.rs` -- pending ops must not be routed; nothing to change.
- `mobile/packages/simian_api/tool/generate.sh` -- regenerates; copy the verified jar from `../story__1-3-contract-catalogue/mobile/packages/simian_api/tool/.cache/` into `tool/.cache/` first (gitignored; the script checks the sha256).
- `mobile/packages/simian_api/.openapi-generator-ignore` -- add the new hand-written test file to it.
- `mobile/packages/simian_api/test/contract_identity_test.dart` -- pattern for `decode`/`roundTrip` and source inspection of `lib/src/api/default_api.dart`.

## Tasks & Acceptance

**Execution:**
- `backend/crates/api/tests/contract_wishlist_reviews.rs` -- new, written first: asserts the I/O matrix and ACs on the YAML (methods, security, pending markers, schemas, status codes, no user-id-like property) -- C-2, T-1.
- `backend/crates/api/tests/contract_identity.rs` -- widen the secured-path test as in the Code Map.
- `mobile/packages/simian_api/test/contract_wishlist_reviews_test.dart` -- new, written first: `Review`/`ReviewPage`/`ReviewInput`/`WishlistList` round-trips (incl. `next_cursor: null`), and the generated methods' HTTP verbs -- T-1.
- `backend/openapi/simian.yaml` -- add schemas `Review`, `ReviewPage`, `ReviewInput`, `WishlistList` and the six paths/eight operations of the matrix.
- `mobile/packages/simian_api/` -- run `tool/generate.sh`; commit the generated output.

**Acceptance Criteria:**
- Given the contract, when `/me/wishlist` and `/me/wishlist/{product_id}` are read, then they define `GET` and `GET`/`PUT`/`DELETE` respectively, each secured by both schemes and pending `8-2-wishlist-api`, with `product_id` a uuid path parameter (AC-1).
- Given the contract, when `GET /products/{id}/reviews` is read, then it is public, takes an optional `cursor`, returns `ReviewPage`, and `Review` requires `id`, `reviewer_label`, `reviewer_key`, `rating` (int 1–5), `comment` (≤ 1,000), `created_at` and has no `user_id`/`email`/`avatar` property (AC-2).
- Given the contract, when `PUT /products/{id}/reviews/mine` and `POST /reviews/{id}/report` are read, then both are secured, pending `8-4-reviews-api`, the PUT body is `ReviewInput` and the POST has no body (AC-2).
- Given the regenerated client, when `dart test` runs, then the manifest check and the new tests pass.

## Design Notes

`Review`: `id` uuid, `reviewer_label` string, `reviewer_key` string (opaque, stable per reviewer; device-side hiding, FR-17.AC-9), `rating` int32 1–5, `comment` string maxLength 1000, `created_at` date-time. `ReviewInput`: required `rating` (1–5), `comment` (minLength 1, maxLength 1000). `GET …/reviews/mine` is added beyond the AC so story 8-5 can pre-fill "Update review" (UX-DR12). Report descriptions say the review stays visible (FR-17.AC-5); the PUT description names the 10/min limit and the `reviews.write_enabled` 503.

## Verification

**Commands:**
- `cargo test -p simian-api --test contract_wishlist_reviews --test contract_identity --test contract_catalogue --test contract_routes --test contract_config` (from `backend/`) -- expected: pass (contract_routes may need `DATABASE_URL` only if it says so; it did not for 4-1).
- `dart test` (from `mobile/packages/simian_api/`) -- expected: pass.
- `bash tool/generate.sh` then `git status --porcelain mobile/packages/simian_api` -- expected: no change after the generated output is committed.

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 27 findings — high 0, medium 2, low 19, false 6, maybe-false 0
- findings:
  - `medium` `patch` Blind: ops with a uuid path parameter or lang lack 400. Patched: `400 ValidationFailed` on listWishlist, the three wishlist entry ops, getMyReview and reportReview; `assert_secured` now checks it.
  - `low` `patch` Blind: GET /me/wishlist/{product_id} 404 means both not saved and unknown product. Patched: the description says so.
  - `false` `reject` Blind: no wishlist cap. Neither the PRD nor the story caps the wishlist; FR-34 asks for a list only.
  - `false` `reject` Blind: Review has no updated_at. AD-18 defines the reviews table without one; ordering by created_at matches it.
  - `low` `patch` Blind: reviewer_key derivation unstated. Patched: description says keyed HMAC, never a user id (AD-18).
  - `low` `reject` Blind: self-report, page size and reviews/mine 404 ambiguity unstated. The reviews/mine 404 is now described (patched with the Edge finding); page size and self-report belong to 8-4, recorded as deferred.
  - `low` `defer` Blind: comment character unit and blank text. Story 8-4 owns validation; deferred.
  - `low` `reject` Blind: tests check less than possible (500/503, Dart appCheck on report/mine). The Rust `assert_secured` covers both schemes on every secured op; extra Dart text checks add little.
  - `low` `patch` Blind: the operation-id test panics on non-method path keys and is misnamed. Patched: filters HTTP methods, renamed to `ac2_all_operation_ids_are_unique_and_openapi_stays_303`.
  - `low` `reject` Blind: Dart `op()` slice may cut wrongly. Same helper accepted in story 4-1; generator is pinned and the tests pass.
  - `low` `patch` Edge: wishlist entry 404 ambiguity. Same patch as above.
  - `low` `patch` Edge: reviews/mine 404 for unknown product. Patched: description says so.
  - `low` `reject` Edge: self-report rule. Deferred with the review text rules; nothing to fix in this story.
  - `low` `patch` Edge: rate limit text fixed at 10 while config can lower it. Patched: names `ratelimit.reviews_per_minute` (at most 10).
  - `false` `reject` Edge: reviewer_label/key have no bounds. Server-generated display values; no client input path.
  - `low` `patch` Edge: operation-id test panic. Same patch as above.
  - `false` `reject` Edge: contract_identity does not assert secured paths stay secured. `assert_secured` in contract_wishlist_reviews.rs asserts it for every new op.
  - `low` `reject` Edge: public list could gain a 401 unnoticed. `ac1_auth_schemes_apply_only_to_me_not_globally` fails if it gains security, which a 401 would need.
  - `low` `reject` Edge: Dart `op()` slicing. Same as Blind.
  - `low` `reject` Edge: Dart does not assert appCheck on report/mine. Same as Blind.
  - `low` `reject` Edge: spec says six paths, the diff adds five. Fix edits this spec.
  - `medium` `defer` VG: new contract tests and client-matches-YAML are not in any gate. Owner action; deferred.
  - `false` `reject` VG other: contract_routes uses literal `{product_id}` for the 404 probe. Pre-existing helper; `ac4_pending_operations_are_not_routed` still catches early routes.
  - `false` `reject` Intent: extra GET /products/{id}/reviews/mine. Needed by story 8-5 AC-2 ("pre-filled Update review"), recorded in Design Notes.
  - `low` `reject` Intent: choices no story text states (idempotent PUT/DELETE, 204/404 check, comment required). Simplest reading recorded as assumptions.
  - `low` `reject` Intent: tests outside the touches list. Contract tests live in backend/crates/api/tests, as in stories 1-3 and 4-1.
  - `low` `reject` Intent: tests are structural, no runtime checks. A contract story has no server; runtime behaviour is 8-2/8-4.

## Auto Run Result

Status: done

- **Change:** wishlist (`GET /me/wishlist`, `GET|PUT|DELETE /me/wishlist/{product_id}`, pending `8-2-wishlist-api`) and reviews (`GET /products/{id}/reviews` public, cursor-paged; `GET|PUT /products/{id}/reviews/mine`; `POST /reviews/{id}/report`, pending `8-4-reviews-api`) added to the contract with schemas `WishlistList`, `Review`, `ReviewPage`, `ReviewInput`; Dart client regenerated.
- **Files:**
  - `backend/openapi/simian.yaml`: the contract.
  - `backend/crates/api/tests/contract_wishlist_reviews.rs`: AC tests on the YAML.
  - `backend/crates/api/tests/contract_identity.rs`: secured-path list widened.
  - `mobile/packages/simian_api/test/contract_wishlist_reviews_test.dart` and `.openapi-generator-ignore`: Dart tests.
  - `mobile/packages/simian_api/{lib,doc,README.md,.openapi-generator/FILES}`: regenerated.
- **Review:** 7 patches applied by the orchestrating agent (1 medium, 6 low); 2 deferred; the rest rejected as logged. The generated client was left out of the review diff (generator output, idempotence checked).
- **Follow-up review:** false (one medium patched).
- **Verification:** `cargo test -p simian-api --test contract_wishlist_reviews --test contract_identity --test contract_catalogue --test contract_routes --test contract_config` all pass; `cargo fmt --check` clean; `dart test` 39 pass; `tool/generate.sh` run twice gives identical trees.
- **Residual risk:** no gate runs these tests (owner action).

- **Round 2:** the round-1 failure was GitHub rejecting the branch push in `open_pr` (`[remote rejected] ... (failed)`, no reason given), not a code problem. The diff has no large files, no secret-like strings and no changes under `.github/`. Re-ran `cargo test -p simian-api --test contract_wishlist_reviews --test contract_identity --test contract_routes --test contract_config` (32 pass) and `dart test` (40 pass). No code change.
- **Round 3:** the round-2 failure was a rebase conflict. The branch still carried its own copies of stories 3-1 and 5-1, which were since squash-merged to `main` (#65, #55). Fixed by replaying only the 8-1 commit onto `origin/main` (`749b7461361875b88a409f7679d823f4dc36d6ff`) with no conflicts. `tool/generate.sh` on the rebased YAML reproduces the committed client byte for byte (no drift). Re-ran `cargo test -p simian-api --test contract_wishlist_reviews --test contract_identity --test contract_routes --test contract_config --test contract_devices` (41 pass), `cargo fmt --check` (clean), `dart test` (63 pass) and the gate's `tests` block (orchestrator 471 pass and 1 skipped; web OK). No contract change.
