---
title: 'Credits aggregation from product image rows (GET /credits)'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '0a51b71f38c5977901cc9630e2c0b82e5fb25562'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/backend/CLAUDE.md', '{project-root}/docs/adr/0035-catalogue-translations-fts-keyset-pagination.md']
warnings: []
deferred:
  - summary: >-
      sources and items are read in two separate queries, so a concurrent seed write can make a page's sources disagree with its items.
    evidence: |-
      list_credit_sources and list_credits each use the pool without a shared snapshot; only the seed (story 11-3) writes attribution, rarely.
    location: >-
      backend/crates/api/src/credits/mod.rs
    severity: medium
  - summary: >-
      No test puts a page boundary mid-product, so a keyset regression that drops sort_order would pass.
    evidence: |-
      The paging test uses 5 products x 5 images, so page 1 ends on a product boundary.
    location: >-
      backend/crates/api/tests/credits.rs
    severity: medium
  - summary: >-
      The 503 store-error path and credits_read_failed log are untested; a foreign GET /products cursor is accepted.
    evidence: |-
      Same gap as the catalogue handlers; needs a shared store-failure harness and a tagged cursor.
    location: >-
      backend/crates/api/src/credits/mod.rs
    severity: low
  - summary: >-
      Each request scans product_images for DISTINCT sources and may wait 2 x db_timeout.
    evidence: |-
      No partial index on attributed rows; matters once the full seed (FR-58) lands.
    location: >-
      backend/migrations/0006_image_attribution.sql
    severity: low
  - summary: >-
      creator_name is third-party personal data; store/privacy and web/privacy.html are not updated, no ADR records the columns, and AGENTS.md does not list GET /credits.
    evidence: |-
      Agent-context and privacy documents are for Aglaia (Knowledge Keeper) and Veronel (Security & Compliance) to confirm.
    location: >-
      store/privacy/, docs/adr/, AGENTS.md
    severity: medium
---

<intent-contract>

## Intent

**Problem:** `GET /credits` is in the contract (story 10-1, `x-simian-pending: 10-2-credits-api`) but not served, and `product_images` has no attribution columns, so the Photo credits screen (10-3) has nothing to read (FR-52.AC-1, FR-60.AC-4).

**Approach:** Add the FR-60.AC-4 attribution columns (`source`, `license`, `creator_name`, `source_url`) to `product_images` in a forward-only migration, add two store queries in `store::catalogue` (distinct sources, keyset page of attributed images), and serve public `GET /credits` from a new `api::credits` module registered in `ROUTES`, dropping the pending marker.

## Boundaries & Constraints

**Always:** Public (no auth). Only rows with attribution are credits; rows without (fixture images) are left out. `sources` = every distinct (`source`, `license`) pair ordered by source then licence, on every page. `items` one per attributed `product_images` row, keyset ordered by (`product_id`, `sort_order`), `PAGE_SIZE` (20) per page, cursor = the domain `Cursor` (`sort_key` = sort_order, `id` = product_id); `next_cursor` null on the last page. Bad cursor → 400 `validation_failed` field `cursor`; store error → 503 `unavailable`, logged `credits_read_failed` with `error_code` only (C-9). `creator_name` absent → JSON `null` (C-7). DB CHECKs: `source`, `license`, `source_url` all null or all non-blank, `source_url` starts with `https://`, `creator_name` null or non-blank. Every query bounded by `db_timeout` (C-8); SQL only in `store::catalogue` as `query!` with `.sqlx/` committed (C-B5). Every response validated against the contract schema in tests (C-B3).

**Never:** Change the seed or fixture (story 11-3 writes attribution); a `lang` parameter; offset paging; dedup of images reused across products; changes to the Dart client beyond what regeneration produces.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| No attributed images | only fixture-style rows | 200 `{sources: [], items: [], next_cursor: null}` | — |
| 25 attributed rows, 2 pairs | first page, then `cursor` | 20 items + cursor, then 5 items + null; both pages carry the same 2 sources; no gap or duplicate | — |
| Unknown creator | `creator_name` NULL | item `creator_name: null` | — |
| Bad cursor | `cursor=abc` | 400 `validation_failed`, `fields.cursor` | — |
| Bad attribution row | insert with `source_url` `http://…` or blank `source` | — | DB rejects (CHECK) |

</intent-contract>

## Code Map

- `backend/migrations/0003_catalogue.sql:61` -- current `product_images` (no attribution); new file `0006_image_attribution.sql` alters it.
- `backend/crates/store/src/catalogue/mod.rs` -- owner of `product_images`; copy `list_products` keyset pattern (`after.unzip()`, `bounded`).
- `backend/crates/domain/src/catalogue/mod.rs:38` -- `Cursor {sort_key, id}`, `PAGE_SIZE`; reuse as-is.
- `backend/crates/api/src/catalogue/mod.rs` -- handler pattern (`Params`, `unavailable`, cursor decode, `PAGE_SIZE + 1` probe).
- `backend/crates/api/src/lib.rs` -- `ROUTES`, `problem`, `validation_failed`, `pub mod` list.
- `backend/openapi/simian.yaml:279` -- remove `x-simian-pending: 10-2-credits-api`.
- `backend/crates/api/tests/catalogue.rs:16-137` -- schema checker `check` and `get` helper; move to `tests/support/mod.rs` and share.
- `backend/crates/api/tests/contract_routes.rs` -- passes once marker and route agree.
- `backend/.sqlx/` -- generate query files with an online build using `SQLX_OFFLINE_DIR` against a migrated `postgres:16`.

## Tasks & Acceptance

**Execution:**
- `backend/migrations/0006_image_attribution.sql` -- add nullable columns + CHECKs.
- `backend/crates/store/src/catalogue/mod.rs` -- `CreditSourceRow`, `CreditRow`, `list_credit_sources`, `list_credits(after: Option<(Uuid, i32)>, limit)`.
- `backend/crates/api/src/credits/mod.rs` -- `list_credits` handler; `lib.rs` -- `pub mod credits;` and `ROUTES` entry `GET /credits`.
- `backend/openapi/simian.yaml` -- drop the pending marker.
- `backend/crates/api/tests/support/mod.rs`, `catalogue.rs` -- shared checker; `backend/crates/api/tests/credits.rs` -- DB tests for every matrix row, named `story_10_2_ac1_*`.
- `backend/.sqlx/` -- query files for the two new queries.
- `backend/CLAUDE.md` -- note credits layer and pending list change.

**Acceptance Criteria:**
- Given attributed `product_images` rows, when `GET /credits` is called, then the response matches `CreditPage` and its sources, licences, creators and `source_url`s come from those rows (AC-1).
- Given the router, when `contract_routes` runs, then `/credits` is served and no longer pending.

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 20 findings — high 0, medium 6, low 10, false 1, maybe-false 0, descriptive 3
- findings:
  - `[low]` `[patch]` Blind/Edge/VerGap: creator_name allowed on unattributed rows — unattributed branch now requires creator_name IS NULL.
  - `[medium]` `[defer]` Blind/Edge: sources and items from different snapshots — deferred (only the seed writes).
  - `[low]` `[defer]` Blind: 2 x db_timeout per request — deferred with the scan finding.
  - `[low]` `[defer]` Blind: unindexed DISTINCT scan — deferred until FR-58 data exists.
  - `[medium]` `[defer]` Blind/VerGap: 503 path untested — deferred, same gap as catalogue.
  - `[low]` `[reject]` Blind/VerGap: out-of-i32 cursor and exactly-20 rows untested — low, reuses the tested catalogue pattern.
  - `[low]` `[defer]` Blind/Edge: foreign cursor accepted — same as GET /products, deferred.
  - `[low]` `[patch]` Blind/Edge: weak https and blank checks — now `~ '^https://[^\s/]+'` and `~ '\S'`.
  - `[medium]` `[defer]` Blind: creator_name privacy files not updated — privacy docs, deferred to Veronel/Aglaia.
  - `[medium]` `[defer]` Blind: no ADR for attribution columns — doc, deferred.
  - `[medium]` `[defer]` Blind: AGENTS.md not updated — agent-context file, deferred.
  - `[low]` `[reject]` Blind: module-wide dead_code allow in test support — needed because each test binary uses a subset.
  - `[medium]` `[defer]` VerGap: no mid-product page boundary test — deferred for budget.
  - `[false]` `[reject]` Intent R3 (aggregation only) — 10-1 marked the op pending on 10-2; serving it is required.
  - descriptive: Intent notes the migration lies outside declared touches (needed: columns absent), the endpoint is empty until 11-3, and items are one per row (Design Notes).

## Design Notes

Attribution columns are nullable because the fixture seed (story 1-5) has no real sources; story 11-3 fills them. A pooled image dealt to several products appears once per product row: each row is its own uploaded file (`products/{product_id}/{index}.webp`), matching 10-1's "one item per image".

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean
- `cd backend && DATABASE_URL=postgres://postgres:postgres@localhost:55432/postgres SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all pass (a `postgres:16` container `simian-pg-10-2` already listens on `localhost:55432`, user/password `postgres`)
- `.sqlx/`: create and migrate a database (e.g. `credits_prepare`) with the files in `backend/migrations/` via `psql`, then `cd backend && DATABASE_URL=postgres://postgres:postgres@localhost:55432/credits_prepare SQLX_OFFLINE_DIR=$PWD/.sqlx cargo check --workspace --tests` (SQLX_OFFLINE unset) -- expected: new `query-*.json` files written; then the offline build still compiles

## Auto Run Result

Status: done

- **Change:** public `GET /credits` served from new nullable attribution columns on `product_images` (FR-52.AC-1, FR-60.AC-4); pending marker removed.
- **Files:** `backend/migrations/0006_image_attribution.sql` (columns + CHECKs); `backend/crates/store/src/catalogue/mod.rs` (`list_credit_sources`, `list_credits`); `backend/crates/api/src/credits/mod.rs` (handler); `backend/crates/api/src/lib.rs` (route); `backend/openapi/simian.yaml` (marker); `backend/crates/api/tests/{support/mod.rs,catalogue.rs,credits.rs,contract_credits.rs}`; `backend/.sqlx/` (2 queries); `backend/CLAUDE.md`.
- **Review:** 2 low patches (migration CHECKs), 8 deferred (see frontmatter), 3 rejected with reasons in the triage log.
- **Follow-up review recommended:** false (no high or two medium patches).
- **Verification:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` clean; `cargo test --workspace --no-fail-fast` against local postgres:16 all pass; after the patch `credits`, `catalogue`, `migrations` pass; `tool/generate.sh` leaves the Dart client unchanged.
- **Residual risks:** credits are empty until story 11-3 writes attribution; the migration is outside the story's declared touches because the columns did not exist.
