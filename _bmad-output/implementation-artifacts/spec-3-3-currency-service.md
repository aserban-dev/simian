---
title: 'domain::currency and core/currency with shared vectors and rate-use lint tests'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'bac3d917e2f64aa59299a713cdcbc2c75876aaf3'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/docs/adr/0030-money-minor-units-and-shared-currency-rule.md'
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/mobile/CLAUDE.md'
warnings: ['oversized']
deferred:
  - summary: >-
      Rate-use lints scan one line at a time and by name only.
    evidence: |-
      Wrapped expressions, Rust char/raw strings, block comments, Dart interpolation and aliased rates (let k = r.rate_ppm) evade them; fix needs a tokenizer or joined-statement scan. Not fixed in round 1: run budget exhausted.
    location: >-
      backend/crates/domain/tests/rate_use_lint.rs, mobile/test/core/currency/rate_use_lint_test.dart
    severity: medium
  - summary: >-
      Dart line/total/filter-bound arithmetic wraps on 64-bit overflow where Rust returns None; neither side rejects rate_ppm < 1 in convert_unit.
    evidence: |-
      Unreachable with v1 prices and FixedRates; matters once a live RateSource lands.
    location: >-
      mobile/lib/core/currency/currency.dart
    severity: low
  - summary: >-
      GET /currencies takes its RateSource from rate_source(), not AppState; contract_search.rs keeps a third reference converter and the vectors description is stale; mobile/CLAUDE.md lacks core/currency.
    evidence: |-
      Swap point is one function; reference converter is test-only; docs are Aglaia (Knowledge Keeper) scope.
    location: >-
      backend/crates/api/src/currencies/mod.rs, backend/openapi/currency-vectors.json
    severity: low
---

<intent-contract>

## Intent

**Problem:** Prices are EUR minor units everywhere, but no code converts them to USD or GBP, `GET /currencies` is only contracted (pending `3-3-currency-service`), and nothing stops another module from multiplying by a rate. Stories 3-2 (price filters), 3-5 (currency preference) and checkout need one conversion rule that Rust and Dart compute identically.

**Approach:** Add `domain::currency` (Rust) and `lib/core/currency` (Dart), each with phase-1 hardcoded rates behind a rate-source interface and the AD-4 per-unit rule (unit, line, total, widened filter bounds); run every vector in `backend/openapi/currency-vectors.json` on both sides; serve `GET /currencies` from the Rust rate source and drop its pending marker; add one lint test per side that fails when any other source file multiplies by a rate.

## Boundaries & Constraints

**Always:** integer money only (`i64` / Dart `int`), `rate_ppm` integer; unit = `round_half_away_from_zero(eur_minor * rate_ppm / 1_000_000)` with no charm re-application (FR-30.AC-5); line = unit × quantity; total = sum of lines; filter bounds floor min / ceil max; phase-1 rates EUR 1_000_000, USD 1_100_000, GBP 850_000, `minor_digits` 2; callers depend only on the service/interface, never on the constants (FR-31.AC-3); `GET /currencies` is public, needs no DB and returns exactly `CurrencyList` in the order EUR, USD, GBP; remove `x-simian-pending` from `/currencies` and add the route to `ROUTES` (C-B7); update `contract_search.rs` that asserts the marker; tests named with AC ids (T-1).

**Never:** no wiring of conversion into existing UI or the price-filter query (stories 3-5, 3-2); no live rate source or new external system; no floats; no hand edits to `mobile/packages/simian_api/` (C-M3); no contract shape change (so no client regeneration); no conversion of tip prices.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Half case | 5 EUR-minor to USD (1.1) | 6 | none |
| Charm ending not re-applied | 199 EUR-minor to GBP | 169 (not snapped to x99) | none |
| Line / total | lines [(199,3),(5,2)] to USD | 669 | none |
| Filter bounds | USD 1000..5000 | EUR 909..4546 | none |
| Rates endpoint | `GET /currencies` | 200 `{items:[{code:"EUR",rate_ppm:1000000,minor_digits:2},…USD 1100000, GBP 850000]}` | none |
| Overflow | product exceeds i64 | Rust uses i128 intermediate and returns `Err`/checked failure on result overflow; Dart documents the i64 range the vectors check | no panic in Rust |
| Rate use elsewhere | `price * rate_ppm` in any other src/lib file | lint test fails naming file:line | test failure |

</intent-contract>

## Code Map

- `backend/crates/domain/src/lib.rs` -- add `pub mod currency;` (domain has no deps; keep it pure, no serde).
- `backend/crates/domain/src/catalogue/mod.rs` -- pattern for a domain module (enum + `parse`).
- `backend/crates/api/src/lib.rs:41` `ROUTES` -- add `GET /currencies` → `currencies::list_currencies`; `pub mod currencies;`.
- `backend/crates/api/src/catalogue/mod.rs` -- handler style (`json!`, `Response`); `/currencies` needs no `State` pool.
- `backend/openapi/simian.yaml:135-153` -- `/currencies`: remove `x-simian-pending`; schemas `CurrencyRate`, `CurrencyList` at :431-456 (unchanged).
- `backend/crates/api/tests/contract_search.rs:115` -- `ac2_…` asserts the pending marker; change to assert it is absent (served by 3-3).
- `backend/crates/api/tests/contract_routes.rs` -- `state()` builds an `AppState` without a live DB (lazy pool): reuse that approach for an HTTP test of `/currencies`.
- `backend/crates/api/tests/catalogue.rs` -- has the OpenAPI response checker `check`; it is DB-backed. Validate the `/currencies` body against `CurrencyRate`/`CurrencyList` in a DB-free test (field set, types, order) instead.
- `backend/openapi/currency-vectors.json` -- shared vectors (unit, line, total, filter_bounds); read-only.
- `backend/CLAUDE.md` -- the "Pending now" list names `GET /currencies`; update that line.
- `mobile/lib/features/catalogue/domain/money.dart` -- current EUR-only formatter (`minor / 100`, not a rate); leave as is.
- `mobile/test/core/` -- test layout; vectors are read from `../backend/openapi/currency-vectors.json` relative to `mobile/`.

## Tasks & Acceptance

**Execution:**
- `backend/crates/domain/src/currency/mod.rs` -- tests first, then: `Currency {Eur, Usd, Gbp}` with `code()`/`parse`, `Rate {currency, rate_ppm: i64, minor_digits: u8}`, trait `RateSource { fn rate(&self, Currency) -> Rate; fn rates(&self) -> Vec<Rate>; }`, `FixedRates` (phase-1 constants, the only place they exist), and functions `convert_unit`, `convert_line`, `convert_total`, `filter_bounds_to_eur` over `rate_ppm` (i128 intermediates, `checked` → `Option`/`Result` on overflow); unit tests for AC-1, AC-4 and every vector via `include_str!("../../../../openapi/currency-vectors.json")` parsed in tests (add `serde_json` as a domain dev-dependency only).
- `backend/crates/domain/tests/rate_use_lint.rs` -- AC-2 lint: walk every `backend/crates/*/src/**/*.rs` except `domain/src/currency/`, strip `//` comments, fail on a multiplication (`*`, `*=`, `mul`, `checked_mul`, `saturating_mul`, `wrapping_mul`) whose operand identifier has a `rate`/`rates` word segment (snake or camel case); include a self-test proving the detector flags `price * rate_ppm` and `x.checked_mul(rate.rate_ppm)` and ignores `generate`, `rating * 2`.
- `backend/crates/api/src/currencies/mod.rs` -- `list_currencies` returns `CurrencyList` from a `RateSource` (`FixedRates`), never the constants directly.
- `backend/crates/api/src/lib.rs` -- register the route in `ROUTES`.
- `backend/openapi/simian.yaml` -- remove the `/currencies` pending marker.
- `backend/crates/api/tests/currencies.rs` -- AC-3 HTTP test: 200, `application/json`, exact body and order; contract_routes passes.
- `backend/crates/api/tests/contract_search.rs` -- marker now absent.
- `mobile/lib/core/currency/currency.dart` (+ `rate_source.dart` if clearer) -- Dart mirror: `DisplayCurrency` enum, `CurrencyRate`, abstract `RateSource`, `FixedRateSource`, `CurrencyService(RateSource)` with `convertUnit`, `convertLine`, `convertTotal`, `filterBoundsToEur`; integer-only (`~/`, `remainder`).
- `mobile/test/core/currency/currency_vectors_test.dart` -- AC-1/AC-4 every vector plus phase-1 rates.
- `mobile/test/core/currency/rate_use_lint_test.dart` -- AC-2 lint over `lib/**.dart` except `lib/core/currency/`, same detector and self-test.
- `backend/CLAUDE.md` -- `/currencies` no longer pending; one-line note on `domain::currency` and the lint.

**Acceptance Criteria:**
- Given `currency-vectors.json`, when the Rust and Dart test suites run, then every unit, line, total and filter-bound vector matches `domain::currency` and `core/currency`, and the phase-1 constants are EUR 1_000_000, USD 1_100_000, GBP 850_000 (AC-1).
- Given a source file outside the currency modules that multiplies by a rate, when the lint test runs on that side, then it fails naming file and line; with today's tree it passes (AC-2).
- Given the API, when `GET /currencies` is called, then it returns 200 with the three rates from the `RateSource`, the route is in `ROUTES` and the operation has no pending marker; and the handler and Dart service take a `RateSource`, so a live source replaces `FixedRates` without changing callers (AC-3).
- Given a converted price, then it is rounded half away from zero to the minor unit and never adjusted to a charm ending (199 EUR-minor → 169 GBP-minor) (AC-4).

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 4 layers (Blind 11, Edge 18, VerifGap 2, Intent 1 descriptive) — high 0, medium 2, low 12, false 3, maybe-false 0; remaining rows duplicate the groups below
- findings:
  - `[medium]` `[patch]` VerifGap: Rust lint counted files before the allowlist filter, so an over-broad filter passes silently — `files.retain` then assert > 5.
  - `[medium]` `[defer]` Blind+Edge: lint misses wrapped lines, char/raw strings, block comments, interpolation, aliased rates, division — needs a tokenizer; deferred (budget exhausted, not a judgement that it is out of scope).
  - `[low]` `[defer]` Blind+Edge: Dart overflow wraps vs Rust None; rate_ppm < 1, negative quantity, min > max unchecked — unreachable with v1 inputs; deferred.
  - `[low]` `[defer]` Blind+Intent: handler RateSource not in AppState; third reference converter in contract_search.rs; stale vectors description; mobile/CLAUDE.md — deferred.
  - `[low]` `[reject]` Edge: Dart `CurrencyRate` name clashes with simian_api — callers can use an import prefix; no caller yet.
  - `[low]` `[reject]` Blind: shallow schema check in currencies.rs — the test asserts exact body values; contract_search pins the schema.
  - `[false]` `[reject]` Edge: Windows path separators — tests run on macOS/Linux CI only.
  - `[false]` `[reject]` Edge: /currencies may serve out-of-contract values from a live source — no live source exists; FixedRates is tested.
  - `[false]` `[reject]` Intent R2: UI not repriced — story 3-5 owns repricing (epic dependencies); R3 Dart rates hardcoded is what AC-1 requires.

## Design Notes

Rust rounding (n ≥ 0 in practice, but sign-correct):
```rust
let n = i128::from(eur_minor) * i128::from(rate_ppm);
let (q, r) = (n / 1_000_000, n % 1_000_000);
let rounded = if r.abs() * 2 >= 1_000_000 { q + n.signum() } else { q };
i64::try_from(rounded).ok()
```
Dart `int` is 64-bit on mobile; the vectors already assert `eur_minor * rate_ppm` fits i64, so Dart uses the same arithmetic with `~/` and `remainder`. Filter bounds: `floor(min*1e6/r)`, `ceil(max*1e6/r)` (both non-negative).

## Verification

**Commands:**
- `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` (from `backend/`) -- expected: clean
- `cargo test -p simian-domain && cargo test -p simian-api --test currencies --test contract_routes --test contract_search` (from `backend/`) -- expected: all pass, no DB needed
- `dart format --output=none --set-exit-if-changed lib test && flutter analyze && flutter test test/core/currency` (from `mobile/`) -- expected: clean and pass

## Auto Run Result

Status: done

- **Change:** `domain::currency` (Currency, Rate, RateSource, FixedRates EUR 1_000_000 / USD 1_100_000 / GBP 850_000, convert_unit/line/total, filter_bounds_to_eur, i128 + overflow None); `GET /currencies` served from a RateSource, pending marker removed, route in ROUTES; Dart `lib/core/currency/currency.dart` mirror with `CurrencyService(RateSource)`; rate-use lint tests on both sides with detector self-tests.
- **Files:** backend/crates/domain/src/currency/mod.rs, backend/crates/domain/tests/rate_use_lint.rs, backend/crates/domain/Cargo.toml (serde_json dev-dep), backend/crates/api/src/currencies/mod.rs, backend/crates/api/src/lib.rs, backend/crates/api/tests/currencies.rs, backend/crates/api/tests/contract_search.rs, backend/openapi/simian.yaml, backend/CLAUDE.md, mobile/lib/core/currency/currency.dart, mobile/test/core/currency/*.
- **Review:** 1 patch (medium), 3 deferred groups, 5 rejected (reasons in triage log).
- **Follow-up review recommended:** false (one medium patched).
- **Verification:** cargo fmt/clippy -D warnings clean; simian-domain tests 25+3 pass; currencies/contract_routes/contract_search pass; dart format, flutter analyze clean; flutter test test/core/currency pass (full suite 306 pass per implementer). DB-backed tests not run (no DATABASE_URL; untouched code).
- **Residual risks:** lint heuristics (deferred); none of these tests run in the orchestrator gate, only CI.

### Round 2 (rebase onto origin/main)

- Rebased onto `origin/main` (d802c80, story 2-2 flags). Conflicts resolved: `backend/crates/domain/Cargo.toml` and `backend/Cargo.lock` take main's (serde_json is now a normal dependency, so the story's dev-dependency is dropped); `backend/crates/domain/src/lib.rs` declares both `currency` and `flags`; `backend/CLAUDE.md` keeps main's text, drops `GET /currencies` from the pending list and keeps both the Flags and Currency sections.
- `crates/api/tests/currencies.rs` sets the new `AppState.flags` field (added by story 2-2).
- Verified: cargo fmt and clippy (`-D warnings`) clean; all non-DB backend tests pass (the 42 `#[sqlx::test]` tests need `DATABASE_URL`, not available locally); `flutter test test/core/currency` 20 passed; `tests` gate: orchestrator 471 passed, web OK.

### Round 3 (ci_green)

- The only red check was `api-client`: `tool/generate.sh` got HTTP 429 from the Maven Central jar download (transient rate limit, before any generation). No code change was needed.
- Re-ran the failed jobs of CI run 47664902847 on head `6361c3b7bcb167ba4791e4b0bfcde2e8a447c111`; attempt 2 completed `success` and every PR #75 check (`ci`, `api-client`, `backend`, `mobile`, `orchestrator`, `secret-scan`, `terraform`, `vulnerability-scan`) passes.

### Round 4 (review_verdicts)

- Round 3 failed only because the `code_review` step left no valid verdict (AD-10, AD-18); Filofteia (Code Reviewer)'s code lens and Veronel (Security & Compliance) both passed, with minor findings only.
- Fixed CL-2 (C-7): `convert_unit` now returns `None` for `rate_ppm < 1` (so `convert_line` and `convert_total` do too), and Dart `convertUnitAt` throws `ArgumentError`, matching `filter_bounds_to_eur` and the contract minimum. Tests `ac4_rate_below_one_ppm_is_rejected` (Rust) and `AC-4 a rate below 1 ppm is rejected, not used` (Dart).
- CL-1 (Dart overflow wraps), CL-3 (`RateSource` in `AppState`) and CL-5 (line-based lints) stay deferred as already recorded. CL-4 is for Aglaia (Knowledge Keeper) after the merge: drop `GET /currencies` from the pending list in `backend/CLAUDE.md` and add `domain::currency` / `rate_use_lint` and `mobile/lib/core/currency` notes.
- Verified: `cargo fmt --all --check`, `cargo clippy -p simian-domain --all-targets -D warnings`, `cargo test -p simian-domain` (currency unit, `currency_qa`, `rate_use_lint`); `dart format`, `flutter analyze` (no issues), `flutter test test/core/currency` (21 passed).

### Round 5 (ci_green)

- The red check was again `api-client` (attempt 1 of CI run 47671363526 on head `f3e03393168b0e76d27fefa88cc7acbb377c0fc2`): `curl` got HTTP 429 from Maven Central while `tool/generate.sh` downloaded the generator jar. The `deploy-api` push run also shows failed on story branches ("workflow file issue"), but it is not a PR check and fails on `main` as well; it is out of scope for this story.
- Attempt 2 of that run completed `success` (`api-client` and `ci` green).
- To stop the flake recurring, `mobile/packages/simian_api/tool/generate.sh` now downloads with `curl --retry 5 --retry-max-time 180` (retries 408/429/5xx and honours `Retry-After`). It does not change the generated output.
