---
title: 'simian-seed binary loading a small deterministic fixture catalogue'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'c7cabcead3990aa41d1153ad3e05106e33f85812'
review_loop_iteration: 0
followup_review_recommended: true
context: ['{project-root}/backend/CLAUDE.md']
warnings: []
deferred:
  - summary: >-
      The seed's DB tests (AC-1 DB part, AC-3 dump, AC-4 counts) and the hand-written .sqlx metadata have not run against PostgreSQL.
    evidence: |-
      No PostgreSQL 17 server was reachable (no local server, Docker daemon down). The offline build proves only that the query hashes match; parameter types and CHECK compliance are unchecked. Settle with `cargo sqlx prepare --workspace --check` and `DATABASE_URL=... SQLX_OFFLINE=true cargo test -p simian-seed`.
    location: >-
      backend/crates/seed/tests/seed.rs; backend/.sqlx/
    severity: high (unverified)
  - summary: >-
      No DB test covers the ON CONFLICT DO UPDATE branch or the extra-image DELETE (re-seed with a changed fixture).
    evidence: |-
      ac3/ac4 re-seed identical data, so replacing DO UPDATE with DO NOTHING or dropping the DELETE would pass. Cannot be run here without PostgreSQL.
    location: >-
      backend/crates/store/src/catalogue/mod.rs upsert_catalogue
    severity: medium
  - summary: >-
      Most product validation rules in fixture::parse have no negative test.
    evidence: |-
      Only empty key, empty es name and product-in-parent-category rejections are tested; price, rating and duplicate-key rules are not.
    location: >-
      backend/crates/seed/src/fixture.rs parse
    severity: low
  - summary: >-
      A database migrated by a newer binary makes the seed's migrate step fail with db_unavailable instead of a specific code.
    evidence: |-
      seed_fixture runs MIGRATOR before upserting; sqlx rejects unknown applied versions. Misleading code only, no data harm.
    location: >-
      backend/crates/seed/src/lib.rs
    severity: low
  - summary: >-
      Fixture image paths name CDN assets that do not exist yet, and no story is recorded as providing them.
    evidence: |-
      Paths under catalogue/categories and catalogue/products are placeholders; the mobile app will show image fallbacks until assets are uploaded.
    location: >-
      backend/data/fixtures/catalogue.json
    severity: low
  - summary: >-
      The fixture has 3 products per leaf and unique sort orders, so it cannot show multi-page cursor paging or the id tie-break on seeded data.
    evidence: |-
      The story 1-4 API tests cover paging with their own rows; story 1-6 may want a larger leaf.
    location: >-
      backend/data/fixtures/catalogue.json
    severity: low
---

<intent-contract>

## Intent

**Problem:** Story 1-4 created the catalogue tables and read API, but no environment or test has catalogue data; `simian-seed` is a stub that exits 2.

**Approach:** `simian-seed seed --fixture` reads a JSON fixture committed under `backend/data/fixtures/` (embedded at build time), derives UUID v5 ids from each entry's seed key, and upserts everything in one transaction through new checked queries in `store::catalogue` (the owner of those tables, C-B2/C-B5).

## Boundaries & Constraints

**Always:** 8 top-level categories, each with subcategories (two levels only), about 50 products; every category and product has a complete `en` row and an `es` row; image values are relative CDN paths, never URLs. Database settings only from `SIMIAN_DATABASE_URL` (required) and `SIMIAN_DB_TIMEOUT_MS` (default 2000) (C-4). Each DB call bounded by a timeout (C-8). Output carries only counts and error codes, never the DB URL (C-9).

**Never:** No network call other than the database; no seeding code in `api`; no migration that inserts data; no new external crate download (UUID v5 is built from the already-locked `sha1` crate with `uuid::Builder::from_sha1_bytes`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Seed fresh DB | `seed --fixture`, migrated or empty DB | migrations applied, all fixture rows present, exit 0, prints counts | — |
| Re-run | same command again | identical rows, same counts, no duplicates | — |
| No args / unknown args | `simian-seed`, `simian-seed seed` | usage on stderr | exit 2 |
| Missing DB URL | `SIMIAN_DATABASE_URL` unset | message naming the variable | exit 1, nothing written |
| Bad timeout | `SIMIAN_DB_TIMEOUT_MS=abc` | message naming the variable | exit 1 |
| DB failure | unreachable DB | prints `db_unavailable`/`db_timeout` | exit 1, transaction rolled back |

</intent-contract>

## Code Map

- `backend/crates/seed/src/main.rs` -- stub to replace: CLI parsing, config, run.
- `backend/crates/seed/Cargo.toml` -- add `tokio`, `uuid`, `serde`, `serde_json`, `sha1`, dev `sqlx`.
- `backend/Cargo.toml` -- workspace deps: add `serde` (derive; `serde_derive` already in `Cargo.lock`) and `sha1 = "0.11.0"` (already locked/cached).
- `backend/crates/store/src/catalogue/mod.rs` -- owner of the five tables; add seed input structs and `upsert_catalogue(pool, timeout, &CatalogueSeed)` running one transaction. Reuse `crate::bounded` (`store/src/lib.rs`).
- `backend/crates/store/src/lib.rs` -- `connect`, `migrate` reused by the seed.
- `backend/migrations/0003_catalogue.sql` -- read-only; CHECKs the fixture must satisfy (original > price, rating 1–5 iff count > 0, en title+description required, thumbnail/detail both or neither).
- `backend/.sqlx/` -- add offline metadata for each new query (`hash` = SHA-256 of the query text, as in the existing files).
- `backend/crates/api/src/config.rs` -- pattern for `SIMIAN_*` parsing.
- `backend/crates/api/tests/catalogue.rs` -- pattern for `#[sqlx::test(migrations = "../../migrations")]`.

## Tasks & Acceptance

**Execution:**
- `backend/data/fixtures/catalogue.json` -- create: categories (key, sort_order, en/es names, subcategories) and products (key, category key, sort_order, prices, ratings, en/es title+description, image paths).
- `backend/crates/store/src/catalogue/mod.rs` -- add `CategorySeed`, `ProductSeed`, `CatalogueSeed` and `upsert_catalogue` (INSERT … ON CONFLICT DO UPDATE per table; images upserted by `(product_id, sort_order)` and extra ones deleted; parents before children; one transaction).
- `backend/.sqlx/*.json` -- add metadata for the new queries.
- `backend/crates/seed/src/{main.rs,fixture.rs,config.rs}` -- fixture parsing/validation and v5 ids (`fixture.rs`), env config (`config.rs`), CLI and run (`main.rs`; a `lib.rs` exposes them to tests).
- `backend/crates/seed/tests/seed.rs` -- DB tests for AC-1, AC-3, AC-4.
- `backend/CLAUDE.md` -- document the seed command.

**Acceptance Criteria:**
- AC-1: Given an empty migrated database, when the seed runs with the fixture, then 8 top-level categories, their subcategories (none deeper) and 45–55 products exist, each with `en` and `es` rows and relative image paths; the fixture is a repo file and `api` does not depend on `seed` (`ac1_…`).
- AC-2: Given `SIMIAN_DATABASE_URL` unset or `SIMIAN_DB_TIMEOUT_MS` invalid, when config is read, then it fails naming the variable; the fixture holds no URL or credential (`ac2_…`).
- AC-3: Given a seed key, when its id is derived, then it is UUID v5 of the simian namespace and a known vector; given two seed runs, a full dump of the five tables is identical (`ac3_…`).
- AC-4: Given a seeded database, when the seed runs again, then row counts are unchanged (`ac4_…`).

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 27 findings — high 0, medium 4, low 15, false 4, maybe-false 4
- findings:
  - `[maybe-false]` `[defer]` (blind) DB tests and hand-written .sqlx never run — needs PostgreSQL 17; recorded in deferred (high, unverified).
  - `[low]` `[defer]` (blind) fixture cannot show multi-page paging — API paging is covered by story 1-4 tests; deferred.
  - `[low]` `[reject]` (blind) no shared sort_order to exercise id tie-break — covered by 1-4 API tests; fixture change not needed for this story.
  - `[medium]` `[patch]` (blind) parse accepts a product in a top-level category — parse now requires a subcategory key; test added.
  - `[low]` `[patch]` (blind) parse does not require product images — parse now requires at least one image (category images stay optional by schema).
  - `[low]` `[reject]` (blind) duplicate sibling sort_order unchecked — fixture has none; adding a guard is extra complexity.
  - `[low]` `[reject]` (blind) i32 overflow maps to db_unavailable — unreachable with a fixture of 1–2 images per product.
  - `[medium]` `[patch]` (blind) epic-1 context rewrite dropped constraints and said flavors dev/prod — reverted the file to the baseline version.
  - `[low]` `[reject]` (blind) cli tests tagged ac1/ac2 for usage and DB-failure rows — naming only; the behaviours are tested.
  - `[maybe-false]` `[defer]` (blind) rollback and extra-image delete untested — needs PostgreSQL; deferred (medium).
  - `[false]` `[reject]` (blind) orphaned rows not recorded — documented in backend/CLAUDE.md and the Design scope (seed never deletes categories/products); fix would edit the spec.
  - `[low]` `[defer]` (blind) placeholder image paths point at missing assets — deferred.
  - `[medium]` `[patch]` (edge) product in a non-leaf category — same root cause as the blind finding; patched.
  - `[low]` `[patch]` (edge) 8 top-level count and product images enforced only by a test — parse now checks both.
  - `[low]` `[defer]` (edge) newer-DB migrate fails as db_unavailable — deferred (low).
  - `[low]` `[reject]` (edge) non-UTF-8 argument panics — not met in everyday use; fix adds branches.
  - `[low]` `[reject]` (edge) non-Unicode SIMIAN_DATABASE_URL reported as missing — not met in practice.
  - `[false]` `[reject]` (edge) upsert_catalogue fails if a caller lists a child before its parent — the only caller (fixture::parse) always pushes parents first.
  - `[medium]` `[patch]` (edge) epic context says flavors dev/prod — reverted with the file.
  - `[low]` `[patch]` (edge) epic context dropped UX/environment constraints — reverted with the file.
  - `[low]` `[patch]` (edge) epic context dropped C-9 fields and problem codes — reverted with the file.
  - `[maybe-false]` `[defer]` (verification-gap) seed DB checks never run, no gate runs them — filed as patch, but no PostgreSQL is reachable here; deferred.
  - `[maybe-false]` `[defer]` (verification-gap) update branch and extra-image delete untested — the test could not be run here; deferred (medium).
  - `[low]` `[defer]` (verification-gap) validator product rules lack negative tests — filed defer; one added for the leaf rule, rest deferred.
  - `[false]` `[reject]` (verification-gap other) duplicate product key overwrites silently — parse rejects duplicate keys (product_keys.insert).
  - `[low]` `[reject]` (intent) migrations use fixed 300 s timeout, not SIMIAN_DB_TIMEOUT_MS — matches the API's migration bound; every call is still bounded (C-8).
  - `[false]` `[reject]` (intent) success path only tested at library level on a migrated DB — the binary's run is a thin wrapper over seed_fixture; the DB gap is already deferred.

## Design Notes

- Ids: `Builder::from_sha1_bytes(sha1(NAMESPACE ‖ "category:<key>" | "product:<key>")[..16])` — identical to RFC 4122 v5; the test checks a vector computed with Python's `uuid.uuid5`.
- The seed applies pending migrations (advisory lock, like the API) before upserting, so it works on a fresh database; seeding stays out of the migrations.
- Fixture is embedded with `include_str!` so the binary needs no working-directory assumption.

## Verification

**Commands:**
- `cargo fmt --all --check` -- clean
- `cargo clippy --workspace --all-targets -- -D warnings` -- clean
- `SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- all non-DB tests pass; DB tests need `DATABASE_URL`

## Auto Run Result

Status: done

**Summary:** `simian-seed seed --fixture` applies pending migrations, then upserts the embedded fixture `backend/data/fixtures/catalogue.json` (8 top-level categories, 16 subcategories, 48 bilingual products, relative image paths) in one transaction with UUID v5 ids through `simian_store::catalogue::upsert_catalogue`. Round 2 restored the round-1 work that was lost to a timeout, reviewed it and patched it.

**Files changed:**
- `backend/crates/seed/src/{main.rs,lib.rs,config.rs,fixture.rs}`: CLI, run, `SIMIAN_*` config, fixture validation and v5 ids.
- `backend/crates/seed/tests/{cli.rs,seed.rs}`: binary and library tests (AC-1 to AC-4).
- `backend/crates/store/src/catalogue/mod.rs`: seed input types and `upsert_catalogue`.
- `backend/.sqlx/*.json` (6): offline metadata for the new queries (hand-written).
- `backend/data/fixtures/catalogue.json`: the fixture.
- `backend/Cargo.toml`, `backend/crates/seed/Cargo.toml`, `backend/Cargo.lock`: dependencies (`serde`, `sha1` already locked).
- `backend/CLAUDE.md`: the seed command.

**Review:** 27 findings. Patched (8 rows, 3 root causes): products must be in a subcategory (medium), the epic-1 context reverted to baseline (medium), and `parse` now enforces 8 top-level categories and at least one image per product (low). Deferred: 6 items (see frontmatter). Rejected: 13, with reasons in the triage log.

**Follow-up review recommended:** true. Two medium entries were patched (high 0, medium 2, low 1). The specific unverified risk is that `upsert_catalogue` and its hand-written `.sqlx` metadata have never run against PostgreSQL.

**Verification:** `cargo fmt --all --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `SQLX_OFFLINE=true cargo test -p simian-seed`: 10 passed (4 CLI, 6 fixture/config/id). 3 `#[sqlx::test]` failed only on `DATABASE_URL must be set`, and so did the existing api DB tests. No PostgreSQL was available.

**Residual risks:** the DB path is unproven; run `cargo sqlx prepare --workspace --check` and the seed DB tests with `DATABASE_URL` before story 1-6 relies on the seeded data.

**Round 3 (rebase fix):** the integrate rebase onto `origin/main` failed on `_bmad-output/implementation-artifacts/epic-1-context.md`: commit 1 had edited it, commit 2 restored the baseline, while main (story 1-6) changed it too. Rebased the branch onto `origin/main` (`33bca05`) taking main's version in both conflicting commits, so the branch no longer touches that file; `backend/CLAUDE.md` merged cleanly (main's text plus the Seed section). After the rebase: `SQLX_OFFLINE=true cargo test --workspace` compiles; `simian-seed` 10 non-DB tests pass; all non-DB api tests pass; DB tests fail only for lack of `DATABASE_URL` (no PostgreSQL available). `python3 -m unittest discover -s web/tests -t web`: OK.

**Round 3 (QA, second rebase):** the integrate rebase failed again because `origin/main` had moved to `43e3d0c` (story 2-1 and its learn PR, which also edit `backend/CLAUDE.md`). Rebased the four branch commits onto `43e3d0c` with no conflicts; `backend/CLAUDE.md` keeps main's text plus the Seed section. The tests already map every criterion (T-1): AC-1 `ac1_*` in `tests/acceptance.rs`, `tests/cli.rs`, `tests/seed.rs`; AC-2 `ac2_*` (config, no secret, no URL in errors); AC-3 `ac3_*` (UUID v5, identical fixture and DB dump); AC-4 `ac4_*` (unique ids, duplicate keys rejected, rerun keeps row counts). After the rebase, `SQLX_OFFLINE=true cargo test -p simian-seed`: 16 non-DB tests pass; the 3 `#[sqlx::test]` cases still fail only on `DATABASE_URL must be set` (no PostgreSQL in this environment).
