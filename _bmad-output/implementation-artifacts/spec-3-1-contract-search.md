---
title: 'Contract for search, filters, sort orders and GET /currencies'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '9d60a94de24a851eea14fc20f3e1cdc420e6f776'
review_loop_iteration: 0
followup_review_recommended: true
context:
  - '{project-root}/docs/adr/0030-money-minor-units-and-shared-currency-rule.md'
  - '{project-root}/docs/adr/0029-openapi-contract-and-generated-dart-client.md'
warnings: []
deferred:
  - summary: >-
      ADR 0030 floor/ceil filter-bound widening misses edge products when rate_ppm is at most 500000.
    evidence: |-
      Display price rounds half away from zero, so the EUR range that displays inside [min, max] is
      [(min-0.5)*1e6/r, (max+0.5)*1e6/r]; floor/ceil of min*1e6/r covers it only when 0.5e6/r < 1.
      v1 rates are 850000..1100000, so unaffected now; a weaker currency or live rate would need the rule widened.
    location: >-
      backend/openapi/currency-vectors.json
    severity: medium
  - summary: >-
      No gate or CI runs the contract, vector or Dart client tests.
    evidence: |-
      AGENTS.md sdlc-commands tests block runs only orchestrator pytest and web unittest; adding cargo and dart test is an owner action.
    location: >-
      AGENTS.md sdlc-commands
    severity: low
---

<intent-contract>

## Intent

**Problem:** `GET /products` in `backend/openapi/simian.yaml` only browses one category; there is no contract for search, filters, sort orders or exchange rates, and no shared conversion vectors, so stories 3-2, 3-3 and 3-4 cannot build against one definition.

**Approach:** Extend the hand-written contract (C-3, ADR 0029) with the search/filter/sort parameters on `GET /products` and a public, pending `GET /currencies`; add `backend/openapi/currency-vectors.json` with the AD-4 vectors (unit, line, total, widened filter bounds); regenerate the Dart client with `tool/generate.sh`; pin all of it with contract tests.

## Boundaries & Constraints

**Always:** OpenAPI 3.0.3; operations not yet served keep `x-simian-pending` (`/currencies` is `3-3-currency-service`; `/products` is served since story 1-4 merged, so it has no marker and its new parameters are served by `3-2-search-api`); money on the wire stays `*_eur_minor` int64 (C-6); price-filter bounds are display-currency minor units (not `_eur_`); invalid input is `validation_failed` (C-7, ADR 0037); every vector carries its own `rate_ppm` so it does not depend on the phase-1 constants.

**Never:** no server handler, route, store or Dart currency code (stories 3-2, 3-3); no hand edits under `mobile/packages/simian_api/lib|doc` (C-M3); no relevance sort or offset pagination; no floats in money.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Browse | `GET /products?category=<uuid>` | page of that category and descendants, default sort `newest` | none |
| Search + filters | `q=lamp&currency=USD&min_price_minor=1000&max_price_minor=5000&min_rating=4&sort=price_asc` | contracted as valid | none |
| Price bound without currency | `min_price_minor=100` only | contract says 400 | `validation_failed`, field `currency` |
| Bad values | `sort=cheapest`, `min_rating=6`, `min_price_minor=-1`, min > max, `currency=JPY` | contract says 400 | `validation_failed` |
| Rates | `GET /currencies` | `{items:[{code,rate_ppm,minor_digits}]}` for EUR, USD, GBP | 429/500/503 problem+json |
| Vector half case | unit 5 EUR-minor at rate 1_100_000 → 5.5 | 6 (half away from zero) | none |

</intent-contract>

## Code Map

- `backend/openapi/simian.yaml` -- contract; `/products` at the `paths` block (category currently `required: true`); add `CurrencyRate` and `CurrencyList` schemas, reusing the `Currency` enum from story 4-1 (owner merge fix) and `/currencies`.
- `backend/crates/api/tests/contract_catalogue.rs` -- story 1-3 tests; `ac1_products_filter_by_category_and_page_by_opaque_cursor` asserts `category` required -> must change to optional (search needs no category). Reuse its `contract`/`resolve`/`param` helpers pattern.
- `backend/crates/api/tests/contract_routes.rs` -- pending operations must 404 from the router; `/currencies` pending is covered automatically.
- `backend/crates/api/src/lib.rs:41` `ROUTES` -- read-only: no new route.
- `mobile/packages/simian_api/tool/generate.sh` -- regenerates the client (Maven Central jar; build-time registries are excluded from the source register).
- `mobile/packages/simian_api/test/contract_round_trip_test.dart` -- hand-written, kept; add a `CurrencyList` round trip and a `listProducts` parameter check.

## Tasks & Acceptance

**Execution:**
- `backend/crates/api/tests/contract_search.rs` -- new tests first (AC-1..AC-3): parameters, enums, `/currencies` shape and pending marker, vectors structure and a reference integer check of every vector -- C-2, T-1.
- `backend/crates/api/tests/contract_catalogue.rs` -- `category` is optional now -- story 3-1 supersedes 1-3's required category.
- `backend/openapi/simian.yaml` -- add parameters, `/currencies`, schemas.
- `backend/openapi/currency-vectors.json` -- AD-4 vectors.
- `mobile/packages/simian_api/` -- run `tool/generate.sh`; extend `test/contract_round_trip_test.dart`.

**Acceptance Criteria:**
- Given the contract, when `GET /products` is read, then it has optional `q`, `category`, `min_price_minor`, `max_price_minor`, `currency` (EUR/USD/GBP), `min_rating` (1..5) and `sort` (`price_asc`, `price_desc`, `rating`, `newest`) (AC-1).
- Given the contract, when `GET /currencies` is read, then it is public, pending `3-3-currency-service`, and returns `CurrencyList` of `{code, rate_ppm int64, minor_digits int32}` (AC-2).
- Given `currency-vectors.json`, when a reference integer implementation of AD-4 runs every vector, then all match, and the regenerated client has `CurrencyList` and the new `listProducts` parameters (AC-3).

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 26 findings — high 0, medium 6, low 13, false 2, maybe-false 0 (5 intent-alignment observations logged as low/descriptive)
- findings:
  - `[medium]` `[defer]` Blind: floor/ceil widening only covers the display rounding margin for rate_ppm > 500000 — true of the ADR 0030 rule itself (pre-existing); v1 rates are 850000..1100000; precondition now stated in the vectors file; deferred.
  - `[low]` `[reject]` Blind: no vector for the re-filter step — re-filter compares unit conversions, already pinned by the unit vectors; adding a section adds surface for little value.
  - `[low]` `[reject]` Blind: no negative vector — money inputs are never negative (prices minimum 0, C-7); a negative case would only constrain unreachable input.
  - `[medium]` `[patch]` Blind: Currency fields unbounded and undocumented — added rate_ppm minimum 1 with its definition, minor_digits 0..3 with a description.
  - `[medium]` `[patch]` Blind: inline sort enum gives Dart `String? sort` — named `ProductSort` schema; client regenerated.
  - `[medium]` `[patch]` Blind: sort semantics (rating direction, unrated, tie-break) missing — documented on ProductSort.
  - `[medium]` `[patch]` Blind: cursor reuse with other parameters undefined — cursor description: 400 validation_failed field cursor.
  - `[low]` `[patch]` Blind: q vs lang and blank q undefined — q description names the lang config, English fallback and blank q = 400 field q.
  - `[low]` `[patch]` Blind: price-bound test weak, min > max unstated — max_price_minor description states the 400 and field.
  - `[medium]` `[patch]` Blind: Dart test greps generated source — replaced with a Dio request-capture test asserting wire keys for listProducts and the /currencies path.
  - `[low]` `[patch]` Blind: vectors claim the Dart suite runs them — wording changed to story 3-3 ownership.
  - `[low]` `[reject]` Blind: overflow guard only on unit vectors — line/total values are tiny; guard would add code without reachable benefit.
  - `[low]` `[reject]` Blind: assumptions not recorded — recorded in Auto Run Result and the run's result JSON; no code fix.
  - `[low]` `[reject]` Blind: duplicated test helpers — the existing contract tests duplicate them by the same pattern; a shared module is unrelated refactoring (C-1).
  - `[low]` `[patch]` Edge: rate_ppm no lower bound — same fix as Currency bounds.
  - `[low]` `[reject]` Edge: CurrencyList items no length/uniqueness — 200 description fixes the three codes; minItems adds nothing a client can rely on beyond that.
  - `[low]` `[patch]` Edge: whitespace q — same fix as q description.
  - `[low]` `[patch]` Edge: cursor reuse — same root as cursor patch.
  - `[low]` `[patch]` Edge: min > max prose only — same root as max_price_minor patch.
  - `[low]` `[reject]` Edge: i64 check only for unit vectors — duplicate of the Blind overflow finding.
  - `[false]` `[reject]` Edge: rate 0 filter vector panics — a loud test failure on a bad vector is correct; rate_ppm is now minimum 1.
  - `[low]` `[patch]` Edge: vectors file Dart claim — same patch as above.
  - `[false]` `[reject]` Edge: floor drops products at rates above 2x — wrong direction: the limit is for rates below 0.5 (see deferred item); not reachable with v1 rates.
  - `[medium]` `[patch]` VerifGap: listProducts query encoding untested — request-capture test added.
  - `[low]` `[defer]` VerifGap: no gate/CI runs cargo/dart tests — owner action (protected sdlc-commands block).
  - `[low]` `[reject]` Intent: descriptive audit (R2 implemented; runtime surface owned by 3-2/3-3; category made optional; rate_ppm per minor unit valid for 2-digit currencies) — no defect beyond rows above.

## Design Notes

`rate_ppm` = target-currency minor units per one EUR minor unit, times 1_000_000 (EUR = 1_000_000). With 2-digit currencies this is the ordinary rate, and `round_half_away_from_zero(eur_minor * rate_ppm / 1e6)` is exact in i64/i128. Filter bounds: `eur_min = floor(min * 1e6 / rate_ppm)`, `eur_max = ceil(max * 1e6 / rate_ppm)`, then re-check display price.

## Verification

**Commands:**
- `cargo test -p simian-api --test contract_search --test contract_catalogue --test contract_routes` (from `backend/`) -- expected: all pass
- `./tool/generate.sh && git status --porcelain .` then `dart test` (from `mobile/packages/simian_api/`) -- expected: pass, re-run leaves no diff

## Auto Run Result

Status: done

- **Round 3 (review CR-1, CR-2, D-1):** reverted the QA r2 commit `813f73d18e6eeac7bc7511c6517d9c778147ed96`, which had put back pre-story-2-1 text in `backend/CLAUDE.md` and `mobile/CLAUDE.md` (lost the `GET /config`/`ClientConfig` paragraph, the `RateLimits` pitfall, the full `.openapi-generator-ignore` list and the `config_contract_test.dart` note). `backend/CLAUDE.md` now lists `GET /currencies` (`3-3-currency-service`) next to `GET /config` as pending. `cargo test -p simian-api --test contract_routes --test contract_config --test contract_search`: 8/5/9 pass.

- **Round 2 (rebase conflict):** rebased onto `origin/main` at `804ee0f` (stories 1-4, 1-6, 2-1). `simian.yaml` merged without conflict; the conflicting generated client files were regenerated with `tool/generate.sh` from the merged YAML (a second run leaves `git diff` empty). Story 1-4 serves `/products` and removed its `x-simian-pending` marker, so the AC-1 test now asserts that `/products` has no marker; the new search parameters are served by `3-2-search-api`.

- **Change:** `GET /products` gains optional `q`, `category` (now optional, includes descendants), `min_price_minor`/`max_price_minor` with `currency`, `min_rating` (1..5) and `sort` (`ProductSort`: price_asc, price_desc, rating, newest; default newest; id tie-break). New public `GET /currencies` (pending `3-3-currency-service`) returns `CurrencyList` of `{code, rate_ppm, minor_digits}`. `currency-vectors.json` holds unit, line, total and filter-bound vectors. Dart client regenerated.
- **Files:** `backend/openapi/simian.yaml` (contract); `backend/openapi/currency-vectors.json` (AD-4 vectors); `backend/crates/api/tests/contract_search.rs` (AC-1..AC-3 tests, reference converter); `backend/crates/api/tests/contract_catalogue.rs` (category optional); `mobile/packages/simian_api/` (regenerated; `test/contract_round_trip_test.dart` CurrencyList round trip and request-capture test).
- **Review:** 13 patch rows (6 medium, 7 low, grouped into 9 fixes), 2 deferred, 11 rejected (reasons in the triage log). Patches were applied by the orchestrating session directly, not by re-engaging the implementation subagent, to stay within budget.
- **Follow-up review recommended:** true — 5 medium entries patched on a first pass; unverified risk: the new contract prose (cursor, blank q, min > max) is documentation only until story 3-2 tests it at the HTTP surface.
- **Verification:** `cargo test -p simian-api --test contract_search --test contract_catalogue --test contract_routes` 12/5/5 pass; `cargo fmt --check` and clippy `-D warnings` clean; `dart test` 18 pass; `tool/generate.sh` re-run leaves no diff.
- **Assumptions:** field names `rate_ppm`, `minor_digits`, `items`; `rate_ppm` is per EUR minor unit (equals the ordinary rate for 2-digit currencies); `category` optional (supersedes story 1-3's required); `min_rating` integer 1..5; `sort` default `newest`; `q` 1..200 chars.
- **Residual risks:** none of these tests run in the gate or CI (owner action); floor/ceil widening is only complete for rate_ppm > 500000 (deferred).
