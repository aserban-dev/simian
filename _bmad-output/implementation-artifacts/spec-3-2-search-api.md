---
title: 'Story 3-2: PostgreSQL full-text search, filters and stable sorts across pages'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '3eccf12f27c70208de193e44e5719a14a286a626'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/backend/CLAUDE.md'
  - '{project-root}/docs/standards/coding.md'
warnings: ['oversized']
deferred: []
---

<intent-contract>

## Intent

**Problem:** `GET /products` (story 1-4) only browses one category by `sort_order`; the contract (story 3-1) now declares `q`, optional `category` (with descendants), `min_price_minor`/`max_price_minor` + `currency`, `min_rating` and `sort` (`price_asc`, `price_desc`, `rating`, `newest`, default `newest`), with a cursor bound to the query that produced it. The server ignores them.

**Approach:** One store query does FTS (existing generated `tsv` columns + GIN indexes of `0003_catalogue.sql`), the category subtree, EUR price bounds, rating and a single ascending keyset over `(sort_key, id)` where descending sorts use a negated key. A new migration adds `products.created_at` for `newest`. The API validates parameters, converts display bounds with `domain::currency::filter_bounds_to_eur`, re-filters rows on `convert_unit` display price, and issues a cursor carrying a fingerprint of the query.

## Boundaries & Constraints

**Always:** SQL only in `simian_store::catalogue` as checked `sqlx::query!` (C-B5), regenerate `backend/.sqlx/`; every DB call bounded by `state.db_timeout` (C-8); conversion only through `simian_domain::currency` (C-6; `crates/domain/tests/rate_use_lint.rs` must stay green — never `x * rate…` outside domain); `id` ascending is the final tie-break; keyset only, no offset; invalid input → 400 `validation_failed` with the contract's field (C-7); test names carry the AC id (T-1); no wall-clock reliance in tests (T-5: insert explicit `created_at`).

**Never:** a relevance sort; an external search service; editing `openapi/simian.yaml`, the generated Dart client, `currency-vectors.json`, or bookkeeping files (`CLAUDE.md`, `AGENTS.md`, sprint status, epic context, ADR index); changing `domain::catalogue::Cursor`'s format (credits use it).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Word in description | `q=word` only in an en description | product returned | — |
| Spanish search | `q=sartén&lang=es`, es title has it | product returned; en-row match also counts | — |
| No category | `q=x` without `category` | searches all categories | — |
| Category descendants | `category=<top>` with 2-level subtree | products of top, children and grandchildren | unknown category → 404 `not_found` |
| Price in USD | `min/max_price_minor` + `currency=USD` | every item's `convert_unit(price_eur_minor, USD rate)` in [min,max]; boundary products widened in SQL but out of range are dropped | — |
| Bound without currency | `min_price_minor=100` | — | 400 field `currency` |
| max < min | `min=500&max=100&currency=EUR` | — | 400 field `max_price_minor` |
| Bad numbers | negative/non-integer price, `min_rating=0`/`6`/`x`, unknown `sort`/`currency` | — | 400 with that field |
| Blank q / long q | `q=%20%20`, 201 chars | — | 400 field `q` |
| Rating filter | `min_rating=4` | only `rating_average >= 4`; unrated excluded | — |
| Each sort across pages | 45+ products with repeated keys, page through | concatenated pages = full order by key then `id` asc; no dups/gaps; `rating` puts unrated last; `newest` = `created_at` desc | — |
| Cursor reuse | cursor from `sort=price_asc` sent with `sort=rating` (or other q/filter/currency/lang) | — | 400 field `cursor` |
| Garbage cursor | `cursor=abc` or a legacy 32-char cursor | — | 400 field `cursor` |
| No matches | `q=zzzz` | `{"items":[],"next_cursor":null}` | — |

</intent-contract>

## Code Map

- `backend/migrations/0003_catalogue.sql` -- already has `product_translations.tsv` (english/spanish config by `lang`, title+description) with GIN `product_translations_tsv_idx`: AC-1 storage exists; do not modify (forward-only).
- `backend/migrations/0007_products_created_at.sql` -- NEW: `ALTER TABLE products ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();` plus `CREATE INDEX products_created_at_idx ON products (created_at DESC, id);` and `products_price_idx ON products (price_eur_minor, id)`.
- `backend/crates/store/src/catalogue/mod.rs:96-138` -- `list_products` (category browse by `sort_order`). Replace with `search_products(pool, timeout, &ProductQuery, after: Option<(i64, Uuid)>, limit)`; `ProductSummaryRow` gains `sort_key: i64` (drop `sort_order` if unused). `category_exists` stays. `upsert_catalogue` untouched (seed relies on the default `created_at`).
- `backend/crates/api/src/catalogue/mod.rs:89-160` -- `list_products` handler: rewrite parameter parsing, cursor and paging. Reuse `lang()`, `unavailable()`, `not_found()`, `image()`, `validation_failed` (`crate::validation_failed(field, reason)`).
- `backend/crates/domain/src/currency/mod.rs:18-107` -- `Currency::parse`, `RateSource::rate`, `convert_unit`, `filter_bounds_to_eur` (call per bound: `filter_bounds_to_eur(min,min,r).0`, `filter_bounds_to_eur(max,max,r).1`). Read-only.
- `backend/crates/api/src/currencies/mod.rs:11` -- `rate_source()` is the API's `RateSource`; use it in the handler.
- `backend/crates/domain/src/catalogue/mod.rs:38-80` -- `Cursor {sort_key: i64, id: [u8;16]}` with 32-char `encode`/`decode`. Read-only; reuse inside the new cursor.
- `backend/crates/api/tests/catalogue.rs` -- story 1-4 tests. Helper `product(pool,id,category,sort)` at :50: also set `created_at = timestamptz '2026-01-01 00:00:00+00' - make_interval(secs => sort)` so `newest` (the default) reproduces the old `(sort, id)` expectations. In `ac3_bad_parameters…` (:183) remove the `"/products"` (no category) case — it is now valid; keep the rest.
- `backend/crates/api/tests/support/mod.rs:106` -- `get(pool, operation, uri, status)` validates every response against the contract; reuse.
- `backend/crates/api/tests/contract_routes.rs` -- `GET /products` is already served; no marker change needed.

## Tasks & Acceptance

**Execution:**
- `backend/migrations/0007_products_created_at.sql` -- add as above -- `newest` needs a creation time (AC-3).
- `backend/crates/store/src/catalogue/mod.rs` -- add `pub enum ProductSort {PriceAsc, PriceDesc, Rating, Newest}` with `code()` (`price_asc`…) and `pub struct ProductQuery { lang: Lang, category: Option<Uuid>, q: Option<String>, min_price_eur_minor: Option<i64>, max_price_eur_minor: Option<i64>, min_rating: Option<i32>, sort: ProductSort }`; implement `search_products` as one `sqlx::query!` (see Design Notes); remove the old `list_products`.
- `backend/crates/api/src/catalogue/mod.rs` -- validate params; compute EUR bounds; build cursor `Cursor{sort_key,id}.encode() + format!("{:016x}", fingerprint)` (48 chars), fingerprint = FNV-1a 64 over a canonical string of every param except `cursor` (`q`, `category`, `min_price_minor`, `max_price_minor`, `currency`, `min_rating`, `sort` resolved to its default, `lang` resolved), fields joined with `\u{1f}`, missing = empty; decode rejects wrong length, bad base64 or a fingerprint mismatch (400 `cursor`). Page loop: fetch `PAGE_SIZE+1` raw rows after the cursor, keep rows whose display price is in range (only when price bounds given), advance the raw keyset to the last fetched row, repeat until `PAGE_SIZE+1` kept or a short fetch; `next_cursor` = the 20th kept row's key when a 21st was kept. Unknown category → 404 before querying.
- `backend/crates/api/tests/search.rs` -- NEW `#[sqlx::test(migrations = "../../migrations")]` tests per AC and matrix row, named `ac1_…` … `ac4_…`, all via `support::get` (contract-validated).
- `backend/crates/api/tests/catalogue.rs` -- helper and case changes in the Code Map.
- `backend/.sqlx/` -- regenerate (delete the stale `list_products` query file).

**Acceptance Criteria:**
- Given products whose English title or description, or Spanish row, contains a word, when `GET /products?q=<word>[&lang=es]`, then they are returned and others are not (AC-1).
- Given USD bounds, when filtering, then every returned item's USD display price lies inside the bounds and a product whose widened-EUR price is in SQL range but whose display price is outside is absent (AC-2); `min_rating` and `category` descendants hold (AC-2).
- Given 45+ products with repeated sort keys, when paging each of the four sorts with `next_cursor`, then the concatenation equals the expected full order with `id` ascending tie-break, without duplicates or gaps (AC-3).
- Given 5,000 products (bulk-inserted with `generate_series` in the test), when 50 `q` searches run sequentially through the router, then the p95 latency is ≤ 500 ms (AC-4, measured with `Instant` on durations only — not an assertion on wall-clock time of day).

## Design Notes

Single store query shape (descending sorts negate the key so the keyset is always `> (key, id)` ascending):

```sql
WITH RECURSIVE scope AS (SELECT id FROM categories WHERE id = $2
  UNION SELECT c.id FROM categories c JOIN scope s ON c.parent_id = s.id),
ranked AS (SELECT p.id, <title/price/rating cols>,
  CASE $7 WHEN 'price_asc' THEN p.price_eur_minor WHEN 'price_desc' THEN -p.price_eur_minor
    WHEN 'rating' THEN -COALESCE(round(p.rating_average * 1000000)::int8, 0)
    ELSE -(extract(epoch FROM p.created_at) * 1000000)::int8 END AS sort_key
  FROM products p JOIN product_translations e ON e.product_id = p.id AND e.lang = 'en'
  LEFT JOIN product_translations t ON t.product_id = p.id AND t.lang = $1
  WHERE ($2::uuid IS NULL OR p.category_id IN (SELECT id FROM scope))
    AND ($3::text IS NULL OR e.tsv @@ plainto_tsquery('english', $3)
         OR t.tsv @@ plainto_tsquery(CASE $1 WHEN 'es' THEN 'spanish' ELSE 'english' END::regconfig, $3))
    AND ($4::int8 IS NULL OR p.price_eur_minor >= $4) AND ($5::int8 IS NULL OR p.price_eur_minor <= $5)
    AND ($6::int4 IS NULL OR p.rating_average >= $6))
SELECT … , i.thumbnail_path, i.detail_path FROM ranked r LEFT JOIN LATERAL (primary image) i ON true
WHERE ($8::int8 IS NULL OR (r.sort_key, r.id) > ($8, $9::uuid)) ORDER BY r.sort_key, r.id LIMIT $10
```

`q` is trimmed only for the blank check; length counted in chars (1–200). A max bound whose EUR conversion overflows means "no upper bound"; a min bound that overflows is 400 `min_price_minor`. Rates come from `currencies::rate_source()`.

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` -- expected: clean.
- `cd backend && DATABASE_URL=postgres://postgres:pw@localhost:55432/postgres SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all pass (a local `postgres:18` container named `simian-3-2-pg` is already running on port 55432).
- Regenerate `.sqlx/` without sqlx-cli: create db `prep`, apply migrations (`for f in migrations/*.sql; do psql …/prep -f $f; done`), then `rm -rf .sqlx && SQLX_OFFLINE_DIR=$PWD/.sqlx DATABASE_URL=postgres://postgres:pw@localhost:55432/prep cargo check --workspace --all-targets` after `touch` on crates with queries (or `cargo clean -p simian-store -p simian-seed -p simian-api`), then build once with `SQLX_OFFLINE=true` to confirm.

## Spec Change Log

- 2026-12-06 (round 2): migration 0007 uses `DEFAULT clock_timestamp()` and backfills existing rows with `now() - sort_order seconds`, instead of `DEFAULT now()` (review finding: one-transaction seed gave every product the same `created_at`, collapsing `newest` to UUID order). KEEP: single store query, negated-key keyset, 48-char fingerprinted cursor, display-price re-filter loop.

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 24 findings — high 0, medium 2, low 11, false 4, maybe-false 0 (7 intent-excluded rejects counted as low/false below)
- findings:
  - `[medium]` `[patch]` blind: `newest` collapses on seeded data (`DEFAULT now()` per transaction) — migration now `DEFAULT clock_timestamp()` + backfill by `sort_order`.
  - `[low]` `[reject]` blind: category listing no longer uses curated `sort_order` — contract (story 3-1) sets default `newest`; backfill keeps sort_order order for existing rows.
  - `[low]` `[defer]` blind: indexes cannot serve the computed `CASE` sort key — AC-4 p95 holds on 5,000 rows; recorded in Residual risks.
  - `[low]` `[reject]` blind: display-filter loop has no round cap — only rows within one minor unit of a bound are dropped (ADR 0030 widening), so rounds are bounded by products at two exact prices; a cap adds a branch.
  - `[false]` `[reject]` blind: rating filter ignores `rating_count` — 0003 CHECK `(rating_count = 0) = (rating_average IS NULL)` makes it impossible.
  - `[low]` `[reject]` blind: `q` matches English row even when es row exists — intent matrix: "en-row match also counts".
  - `[low]` `[reject]` blind: fingerprint over raw text — clients reuse the same query string; differently spelled equal queries only get a 400.
  - `[low]` `[reject]` blind: `filter_bounds_to_eur` called with dummy 0 — helper has no min<=max check (tests pass); spec Design Notes prescribe per-bound use.
  - `[low]` `[patch]` blind: test gaps (multi-round loop, paging under price filter, overflow) — added `ac2_display_filter_refetches_to_fill_pages` and overflow cases.
  - `[low]` `[defer]` blind: AC-4 timing test flake risk on shared CI — recorded in Residual risks.
  - `[low]` `[reject]` blind: 32-char cursors now 400 — intent matrix requires rejecting legacy cursors.
  - `[low]` `[patch]` edge: NUL in `q` → 503 — `q` containing `\0` is now 400 field `q`; test added.
  - `[false]` `[reject]` edge: GBP min overflow → 400 instead of empty — spec Design Notes define 400; test added.
  - `[low]` `[reject]` edge: no loop round cap — same as above.
  - `[medium]` `[patch]` edge: seed `created_at` identical — same root cause as first row.
  - `[false]` `[reject]` edge: rate change between pages — rates are a static compiled source (`currencies::rate_source`).
  - `[low]` `[reject]` edge: mobile order change / cached cursors — intent (contract default `newest`, legacy cursor rejection).
  - `[low]` `[patch]` gap: refetch loop never run twice — new test with 10 dropped rows in the first fetch, paged with `next_cursor`.
  - `[low]` `[patch]` gap: cursor reuse with changed `category`/`min_price_minor`/`currency` untested — three cases added.
  - `[low]` `[patch]` gap: overflow branches untested — min overflow 400 and max overflow "no bound" tests added.
  - `[false]` `[reject]` gap-other: default listing UUID order on seed — fixed by the migration patch (duplicate).
  - `[low]` `[reject]` intent: default order change for mobile — intent/contract.
  - `[low]` `[reject]` intent: category scope widened to all descendants — intent requires descendants.
  - `[low]` `[defer]` intent: AC-4 measured on one query shape — Residual risks.

## Auto Run Result

Status: done

- **Change:** `GET /products` now serves story 3-1's search contract: FTS over `product_translations.tsv` (English row + requested language), optional `category` with all descendants, display-currency price bounds (widened to EUR in SQL, re-filtered on `convert_unit` display price), `min_rating`, sorts `price_asc`/`price_desc`/`rating`/`newest` (default) with `id` tie-break over one ascending keyset, and a 48-char cursor bound to the query by an FNV-1a fingerprint.
- **Files:**
  - `backend/migrations/0007_products_created_at.sql` — `products.created_at` (`clock_timestamp()` default, backfill), created-at and price indexes.
  - `backend/crates/store/src/catalogue/mod.rs` — `ProductSort`, `ProductQuery`, `search_products` (replaces `list_products`); `ProductSummaryRow.sort_key`.
  - `backend/crates/api/src/catalogue/mod.rs` — parameter validation, EUR bounds, fingerprinted cursor, display-filter page loop.
  - `backend/crates/api/tests/search.rs` — AC-1..AC-4 tests (8), all contract-validated.
  - `backend/crates/api/tests/catalogue.rs` — explicit `created_at`; `/products` without category is valid now.
  - `backend/.sqlx/` — new search query, stale list query removed.
- **Review:** 6 patches applied (1 medium, 5 low), 3 deferred (low), 15 rejected with reasons above. Follow-up review: false (one medium patched).
- **Verification:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` clean; `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` all green against local postgres (container `postgres:18`, not 16).
- **Residual risks:** the computed `CASE` sort key cannot use an index, so every page sorts the filtered set (fine at 2,304–5,000 rows); AC-4 is a timing test that may flake on a slow CI runner; mobile cached 32-char cursors from before deploy get 400 once; `backend/CLAUDE.md` catalogue section (listing order, `list_products`, the "server behind the contract" pitfall) needs Aglaia (Knowledge Keeper) to update it.
