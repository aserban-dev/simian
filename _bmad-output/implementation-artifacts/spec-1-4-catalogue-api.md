---
title: 'Catalogue tables, translations and keyset-paginated public read endpoints'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'a4f9a5c1c7d4899312338a7e531ae2d248a10a62'
review_loop_iteration: 1
followup_review_recommended: true
context: ['{project-root}/backend/CLAUDE.md', '{project-root}/docs/adr/0035-catalogue-translations-fts-keyset-pagination.md']
deferred:
  - summary: >-
      DB-backed catalogue tests and the hand-written .sqlx metadata have never run against PostgreSQL.
    evidence: |-
      No PostgreSQL or sqlx-cli in the build environment (same as story 2-5). Run DATABASE_URL=... SQLX_OFFLINE=true cargo test --workspace --no-fail-fast and cargo sqlx prepare --workspace --check.
    severity: medium
  - summary: >-
      The listing query's OR filters (category or parent, optional cursor) keep it from using products_category_sort_idx.
    evidence: |-
      Correct results; a full scan of the category tree per page. Fine for the ~50 fixture products; revisit with the full seed (FR-58) or the search/sort stories.
    location: backend/crates/store/src/catalogue/mod.rs
    severity: low
  - summary: >-
      The schema allows categories deeper than two levels; a third level would be hidden from /categories and the parent listing.
    evidence: |-
      Assumed two levels (top level and subcategory), as in the spec. Story 1-5's seed must load only two levels.
    location: backend/migrations/0003_catalogue.sql
    severity: low
  - summary: >-
      A row without an English translation is left out of the results without any error. The cursor is not tied to the category it came from.
    evidence: |-
      AD-10 says the English row always exists; the seed (1-5) must guarantee it.
    severity: low
---

# Catalogue tables, translations and keyset-paginated public read endpoints

<intent-contract>
Story 1-4 from `_bmad-output/planning-artifacts/epics.md`: migrations for the catalogue tables owned by `store::catalogue`; `GET /categories`, `GET /products` (opaque keyset cursor) and `GET /products/{id}` served as in `backend/openapi/simian.yaml`, with per-field English fallback, C-7 nulls and contract-validated integration tests.
</intent-contract>

## Acceptance Criteria

- AC-1: Given the migrations, when they are applied, then `categories`, `category_translations`, `products`, `product_translations` and `product_images` exist (test `ac1_migrations_create_the_catalogue_tables`).
- AC-2: Given 8 top-level categories and subcategories, when `GET /categories`, then the top level is in `sort_order` and each has its children in `sort_order` (`ac2_…`).
- AC-3: Given 45 products in two subcategories with repeated sort keys, when paging `GET /products?category=<top>` by `next_cursor`, then all 45 come back once, in (sort_order, id) order, and the last `next_cursor` is null. Bad cursor, lang or category gives 400 `validation_failed`, and an unknown category gives 404 (`ac3_…`, domain `ac3_cursor_…`).
- AC-4: Given an `es` row with only a title, when `lang=es`, then the title is Spanish and the description English. When there are no ratings or discount, `rating_average`, `original_price_eur_minor` and `discount_percentage` are null (`ac4_…`).
- AC-5: Given images inserted out of order, when `GET /products/{id}`, then the images come back in `sort_order` as paths. An unknown id gives 404 `not_found`, and a malformed id gives 400 (`ac5_…`).
- AC-6: Every response in these tests is validated against the contract schema for its status and content type, and a validator self-test proves it rejects bad bodies (`ac6_…`).

## Code Map

- `backend/migrations/0003_catalogue.sql`: the tables, a CHECK that enforces C-7 for ratings, generated `tsv` columns with GIN indexes (AD-10), and the keyset index.
- `backend/crates/domain/src/catalogue/mod.rs`: `Lang`, `Cursor` (base64url of an i64 sort key and the 16 id bytes), `discount_percentage`, `rating_average`, `PAGE_SIZE` = 20.
- `backend/crates/store/src/catalogue/mod.rs`: five checked queries. `bounded` moved to `store/src/lib.rs`, shared with `jobs`.
- `backend/crates/api/src/catalogue/mod.rs`: handlers. `lib.rs`: routes and the `validation_failed` problem with `fields`.
- `backend/openapi/simian.yaml`: the `x-simian-pending` markers are removed now that these operations are served.
- `backend/.sqlx/`: offline metadata for the new queries (hand-generated; the hashes are checked).

## Design Notes

- Listing sort key: `products.sort_order` (the featured order the seed sets), with id as the tie-break. Sort and filter options come in later stories.
- `alt_text` is the localised category name or product title; there is no separate alt-text column.
- A `category` filter on a top-level id also lists its subcategories' products.
- A discount that rounds to 0% is reported as no discount: both `original_price_eur_minor` and `discount_percentage` are null.

## Review Triage Log

- Round 1 (one adversarial reviewer, to stay within the run budget). Fixed: a 0% discount was shown as a discount; a malformed path id reported the field `query`; added a test for a cursor outside the int4 range. Deferred: see frontmatter.
- Round 2 (gate feedback, run 20261205-190841-full). Fixed CL-1 (C-2): the AC-4 test `ac4_ratings_with_count_show_the_average_and_no_discount_is_null` set `original_price_eur_minor = 1999` on a 1999 product, which the migration's `CHECK (original_price_eur_minor > price_eur_minor)` rejects. It now uses 2000, a 0.05% discount that rounds to 0%, so both discount fields are still null. Checked every other test insert against the 0003 CHECKs by hand; none violates one. CL-2 (tests never run, hand-written `.sqlx`) and CL-3 (index use) remain deferred: no PostgreSQL server or image here, and pulling one would contact an unregistered external system.

## Auto Run Result

Status: done. Verified: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, and all non-DB tests pass. The `#[sqlx::test]` tests could not run because no PostgreSQL is available; they fail only on the missing `DATABASE_URL`, as the existing jobs and probe tests do.

Round 2: CL-1 fixed. `cargo fmt --check` and `cargo clippy --all-targets -D warnings` are clean and all non-DB tests pass. The DB tests still stop at the missing `DATABASE_URL`, so the owner (or a PostgreSQL-backed CI job) must run `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` and `cargo sqlx prepare --workspace --check` before merge.
