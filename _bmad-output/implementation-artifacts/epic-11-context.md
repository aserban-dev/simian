# Epic 11 Context: The real catalogue: seeding and image pipeline

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

The owner fills each environment with 2,000-5,000 deterministic, brand-free, non-food products, with seeded reviews and licensed images re-hosted on R2, using the `simian-seed` CLI. The catalogue must be reproducible (two runs are byte-identical) and every product must have a working image.

## Stories

- Story 11.1: Deterministic catalogue generator (en/es, brand-free)
- Story 11.2: Seeded reviews
- Story 11.3: Image pipeline to R2
- Story 11.4: Seed verify step
- Story 11.5: Dev-only image and template sources

## Requirements & Constraints

Seed CLI (FR-57): `simian-seed` lives in the backend workspace and is run by a human or CI, never by the API (the API has no code path that runs seeding). It targets a chosen environment's database and R2 bucket from configuration; secrets come from the environment or Key Vault, never the repo.

Catalogue generation (FR-58), acceptance criteria verbatim:
- FR-58.AC-1: A run produces between 2,000 and 5,000 products, each in one of the 8 top-level categories or their subcategories.
- FR-58.AC-2: Titles follow the attribute + material + item + variant template; descriptions are templated; no title or description contains a name from a maintained brand blocklist. [ASSUMPTION] The blocklist lives with the generator.
- FR-58.AC-3: Template categories `groceries`, `vehicle` and `motorcycle` are excluded; no food or beverage product exists.
- FR-58.AC-4: Prices fall in the per-category band, are biased to the low end, end in `.99` or `.49`, and a subset carries a `discount_percentage`.
- FR-58.AC-5: The RNG is seeded per product ID: two runs produce identical products, prices, ratings and image assignments.
- FR-58.AC-6: Titles and descriptions are generated in each supported language (FR-29.AC-5). [ASSUMPTION]
- FR-58.AC-7: DummyJSON is used for structure only; no DummyJSON or FakeStoreAPI record or image reaches a public build.

Success metric SM-3 (catalogue integrity): 100% of products have at least one image returning HTTP 200; 0 real brand names; two seed runs produce byte-identical catalogue data (checked by the verify step and the determinism test).

Reviews (FR-59): each product's `rating_average` and `rating_count` match its seeded reviews; reviews are deterministic per product id and contain no real person's name.

Images (FR-60 to FR-62):
- Found through a maintained category-to-query map, never by product title.
- 30-60 images pooled per subcategory, dealt round-robin; one primary plus 0-2 extras per product.
- Resized to 300 and 1200 px, WebP, EXIF stripped, uploaded to `products/{product_id}/{index}.webp`.
- `ProductImage` rows keep `cdn_path`, `sort_order`, `source`, `source_url`, `creator_name`, `license` and a generated `alt_text`.
- A manual-override CSV (`product_id, image_url`) wins.
- Idempotent, cached locally, throttled to the limits in `docs/source-register.md`.
- Verify fails non-zero with a list of offenders if a product lacks an image or a `cdn_path` is not HTTP 200.
- Public builds use only Pixabay and Openverse results licensed CC0 or Public Domain Mark. Pexels only if the owner decides OD-3. No Unsplash. Lorem Picsum, DummyJSON and FakeStoreAPI are dev builds only. No source is called until its source-register row is `Approved`.

## Technical Decisions

- The `seed` crate (`simian-seed`) sits on `domain` and `store`; `api` never depends on `seed`. Subcommands: `seed`, `verify`, `reviews`, `flags`. Image code goes in `seed::images`.
- Product ids are deterministic UUID v5 from the seed key; server-created ids are UUID v7.
- Money is integer EUR minor units (`*_eur_minor: i64`), stored once in EUR, and converted only for display. The price bands are in EUR.
- Catalogue (AD-10): localised text is in `*_translations(entity_id, lang, ...)` rows with generated `tsvector` columns. The English row always exists and is the fallback. Images are stored as R2 paths only; the client joins them with the CDN base URL.
- Reviews (AD-18): `reviews.user_id` is NULL for seeded reviews. `reviewer_label` is a generated name. Ratings are written only through `recompute_rating`.
- Outbound calls go through the one shared HTTP client (AD-16), which enforces source-register approval, hosts, timeouts and backoff. A persistent throttle or block stops the system (AD-19), and throttle events are rows in `system_throttle_events`.
- Dev-only sources are gated behind the `dev-sources` cargo feature; CI fails if a public build enables it.
- The existing story 1-5 fixture seed (`simian-seed seed --fixture`, `backend/data/fixtures/catalogue.json`) is the base to extend. Inputs live in repo files: templates in `backend/data/templates/`, the brand blocklist in `backend/data/brand-blocklist/`, the category-to-query map in `backend/data/category-queries.yaml`, and overrides in `backend/data/image-overrides.csv`.

## Cross-Story Dependencies

- 11.1 depends on 1-5 (seed fixture catalogue).
- 11.2 depends on 11.1 and 8-4 (reviews API).
- 11.3 depends on 11.1 and 2-4 (system blocks and holds).
- 11.4 depends on 11.3.
- 11.5 depends on 11.3.
- Image assignments must be deterministic, so 11.3 builds on the product ids that 11.1 generates.
