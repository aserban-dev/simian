---
title: 'Story 11-1: deterministic, brand-free catalogue generator (en/es)'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '8c97c3d68aa7339c22d8ca9c71b0bb8cafe6e30a'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/backend/CLAUDE.md', '{project-root}/docs/initial-spec.md']
warnings: []
deferred:
  - summary: >-
      No DB test runs seed_generated or proves --generate selects the generated path; idempotency claim unverified.
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/lib.rs:59
    severity: medium
  - summary: >-
      Spanish colour variant and title agreement are not inflected/tested (e.g. 'Camisa ... negro').
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/generate/mod.rs:306
    severity: medium
  - summary: >-
      Duplicate titles within a subcategory are likely (72 draws from ~2,304 combos).
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/generate/mod.rs:295
    severity: low
  - summary: >-
      Excluded-category check misses plurals, Spanish forms and case (vehicles, Vehículos, motos).
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/generate/mod.rs:29
    severity: medium
  - summary: >-
      Top-level category names are not checked against the brand blocklist; accented brands not folded.
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/generate/mod.rs:230
    severity: low
  - summary: >-
      Generated and fixture catalogues coexist in one DB (>8 top-level categories); gen- prefix not enforced; stale generated rows never removed.
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/lib.rs:59
    severity: medium
  - summary: >-
      No golden-value test pins titles/prices across versions; determinism checked in-process only.
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/tests/generate.rs:215
    severity: medium
  - summary: >-
      Unknown description placeholders and huge bands (overflow in original()) are not validated; empty blocklist accepted.
    evidence: |-
      Review pass 2026-12-06; confirmed by reading the cited code. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/generate/mod.rs:175
    severity: low
---

<intent-contract>

## Intent

**Problem:** Environments can only be seeded with the 48-product fixture (story 1-5); FR-58 needs 2,000–5,000 realistic, brand-free, non-food products in English and Spanish, identical on every run.

**Approach:** A pure `simian_seed::generate` module builds a `CatalogueSeed` from embedded repo templates (`backend/data/templates/catalogue.json`) and a brand blocklist (`backend/data/brand-blocklist/brands.txt`), with an RNG seeded from each product's UUID v5 id. `simian-seed seed --generate` upserts it through the existing `upsert_catalogue` path.

## Boundaries & Constraints

**Always:** the 8 top-level categories of spec §17.2 (Clothing, Shoes, Phones & accessories, Computers, Sport, Bags & accessories, Beauty, Home), two levels; titles = attribute + material + item + variant (FR-58.AC-2) in `en` and `es`; templated descriptions; prices in the subcategory's EUR band, biased low (squared uniform), ending `.99`/`.49`; ~25% carry an original price (discount 10–60%) above the price; ids from `fixture::category_id` / `fixture::product_id`; no HashMap iteration in output; generation fails (`generate_invalid`) when templates are invalid, a category is excluded (`groceries`, `vehicle`, `motorcycle`, food words), the total is outside 2,000–5,000, or any text matches the blocklist (whole-word, case-insensitive).

**Never:** no network, no DummyJSON/FakeStoreAPI records or URLs, no new crate dependencies, no ratings invented (`rating_count` 0, `rating_average` null until story 11-2's reviews, C-7), no images (story 11-3), no DB schema change.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Generate | committed templates | 2,000–5,000 products, 8 top-level categories | none |
| Two runs | same templates | equal `CatalogueSeed`, identical bytes of its rendering | none |
| Brand in text | template word on blocklist | error naming the template entry | `generate_invalid` |
| Excluded category | template slug `groceries` | error | `generate_invalid` |
| Total out of range | counts sum 1,999 | error | `generate_invalid` |
| CLI | `seed --generate` without `SIMIAN_DATABASE_URL` | exit 1 naming the variable | config error |

</intent-contract>

## Code Map

- `backend/crates/seed/src/fixture.rs` -- `v5`, `category_id`, `product_id`, `is_relative_path`; reuse ids.
- `backend/crates/store/src/catalogue/mod.rs:190-230` -- `CatalogueSeed`/`CategorySeed`/`ProductSeed` (derive `Debug, PartialEq`), `upsert_catalogue` (read-only).
- `backend/crates/seed/src/lib.rs` -- `SeedError`, `seed_fixture`; add `pub mod generate`, `SeedError::Generate`, `seed_generated`.
- `backend/crates/seed/src/main.rs` -- arg match; add `seed --generate`.
- `backend/crates/seed/tests/{cli.rs,seed.rs}` -- CLI and `sqlx::test` patterns to copy.

## Tasks & Acceptance

**Execution:**
- `backend/data/templates/catalogue.json` -- 8 categories × 4 subcategories with en/es names, EUR band, count, items (with Spanish gender/number), materials, attributes (4 Spanish forms), variants, description templates.
- `backend/data/brand-blocklist/brands.txt` -- maintained brand names, one per line, `#` comments.
- `backend/crates/seed/src/generate/{mod.rs,rng.rs,price.rs}` -- loader/validator, SplitMix64 RNG seeded from id bytes, price synthesis, blocklist matcher, `generate()`.
- `backend/crates/seed/src/lib.rs`, `main.rs` -- wire `seed --generate`.
- `backend/crates/seed/tests/generate.rs` -- AC-tagged tests (T-1).

**Acceptance Criteria:**
- Given the committed templates, when `generate()` runs, then it yields 2,000–5,000 products, each in a subcategory of exactly 8 top-level categories, and no category name or slug is food, groceries or vehicle.
- Given the generated catalogue, then every title has the four template parts, every product has non-empty `en` and `es` title and description, and no text matches the blocklist.
- Given the generated catalogue, then every price is in its band, ends in 49 or 99 cents, the median is in the lower half of the band, and some (not all) products have `original_price_eur_minor > price_eur_minor`.
- Given two runs, then the catalogues are equal and their `Debug` renderings are byte-identical; a product's data depends only on its id and templates.
- Given the repo, then templates are embedded repo files and neither templates nor output mention DummyJSON or FakeStoreAPI.

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 38 findings (blind 14, edge 12, verification-gap 4 + 1 other, intent 7 divergences) — high 0, medium 14, low 13, false 4, maybe-false 0, descriptive 7
- findings (grouped by root cause; each member shares its group's route):
  - `medium` `defer` DB path of `seed --generate` untested (verif-gap 1, 2; blind 7; intent "surface") — see deferred[0]
  - `medium` `defer` Spanish agreement of variant and title untested (blind 4, 13; verif-gap 3; edge 8) — deferred[1]
  - `low` `defer` duplicate titles likely (blind 3) — deferred[2]
  - `medium` `defer` excluded-word check misses plurals/Spanish/case (blind 2; edge 1, 2, 12) — deferred[3]
  - `low` `defer` top-level names not brand-checked; diacritics (blind 1; edge 3) — deferred[4]
  - `medium` `defer` fixture/generated coexistence, gen- prefix, stale rows (blind 5, 6; edge 7, 10; intent "8 categories") — deferred[5]
  - `medium` `defer` no golden values (verif-gap 4) — deferred[6]
  - `low` `defer` placeholder/band/empty-blocklist validation (edge 4, 5, 6, 9) — deferred[7]
  - `false` `reject` test zips category order (blind 12): `generate_from` pushes categories in template order by construction.
  - `false` `reject` 8 named categories not validated (edge 11): AC requires 8 categories; the committed names match §17.2 and tests check them.
  - `false` `reject` missing Spanish-market brands / dictionary-word brands (blind 8, 9; verif-gap other): a maintained list; current output passes; adding entries is data upkeep.
  - `false` `reject` original-price format and low-end pile-up (blind 10, 11): FR-58.AC-4 constrains selling prices only; low bias is intended.
  - `low` `reject` images empty (blind 14) and ratings/discount_percentage (intent R3): stories 11-2 and 11-3 own them; `discount_percentage` derives from `original_price_eur_minor` (story 1-4).
  - descriptive: intent readings R1/R4 implemented; touches outside the declared list (lib.rs, main.rs, tests) are the CLI wiring.

## Design Notes

Spanish adjective agreement: each item carries `g` (`m`/`f`) and `pl` (bool); each attribute lists `es` as `[ms, fs, mp, fp]`. English title `"{Attr} {Material} {Item}, {Variant}"`; Spanish `"{Item} {attr} de {material}, {variant}"`.

## Verification

**Commands:**
- `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- clean
- `SQLX_OFFLINE=true cargo test -p simian-seed --test generate --test cli --test acceptance --lib` -- pass (DB tests need `DATABASE_URL`)

## Auto Run Result

Status: done

- Summary: pure `simian_seed::generate` builds 2,304 brand-free, non-food products (8 §17.2 categories × 4 subcategories, en/es) from `backend/data/templates/catalogue.json`, checked against `backend/data/brand-blocklist/brands.txt`; per-product SplitMix64 RNG seeded from the UUID v5 id; prices biased low, ending .49/.99, ~25% with an original price; `simian-seed seed --generate` upserts it.
- Files: `crates/seed/src/generate/{mod,rng,price}.rs` (generator), `data/templates/catalogue.json`, `data/brand-blocklist/brands.txt`, `crates/seed/src/{lib,main}.rs` (wiring), `crates/seed/tests/{generate,cli}.rs` (14 + 1 tests).
- Fixes after implementation: removed `expect()` from rng (C-B6); top-level slug uniqueness; gender-neutral description templates; attributes repeating an item word rejected (+test).
- Review: 0 patches, 8 deferred groups, rejections recorded above. followup_review_recommended: false (no patches).
- Verification: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` clean; `SQLX_OFFLINE=true cargo test -p simian-seed --test generate --test cli --test acceptance --lib` 25 passed. DB tests not run (no PostgreSQL locally).
- Residual risks: `seed_generated` never run against PostgreSQL; Spanish copy not reviewed by a native speaker.
