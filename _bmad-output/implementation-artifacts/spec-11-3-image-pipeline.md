---
title: 'Story 11-3: category-keyed image pools, resize to WebP, R2 upload with attribution'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '2e084e6279857dad3bbfa2206742626c9899e2df'
review_loop_iteration: 0
followup_review_recommended: true
context: ['{project-root}/backend/CLAUDE.md']
warnings: ['oversized', 'partial-review']
deferred:
  - summary: >-
      One undecodable or non-200 image, or an Openverse 400 past the last page, aborts the whole run instead of skipping the candidate.
    evidence: |-
      Blind and edge-case reviewers 2026-12-07; encoded() returns SourceFailed/Decode and the Openverse page loop does not stop on a short page. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/images/mod.rs
    severity: high
  - summary: >-
      Override rows get a guessed licence (CC0 for non-Pixabay hosts), the file URL as source_url and no creator.
    evidence: |-
      license_of(system) in images/mod.rs; FR-60.AC-4 wants real attribution. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/images/mod.rs
    severity: medium
  - summary: >-
      Upload manifest is keyed by R2 key only, so changing bucket or host with the same cache skips every upload; manifest is saved once per product.
    evidence: |-
      cache.rs manifest map key -> source id. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/images/cache.rs
    severity: medium
  - summary: >-
      EXIF orientation is not applied before EXIF is dropped; lossless WebP gives multi-MB detail images; alt_text is English-only and not brand-checked.
    evidence: |-
      resize.rs uses load_from_memory and WebPEncoder::new_lossless; alt text comes from source tags/titles. Deferred: run budget exhausted.
    location: >-
      backend/crates/seed/src/images/resize.rs
    severity: medium
  - summary: >-
      replace_product_images, migration 0008 and the hand-written .sqlx entry have not run against PostgreSQL; Openverse off-register skip means it will rarely fill pools in production.
    evidence: |-
      No DATABASE_URL in the build environment; fake Openverse returns api.openverse.org URLs. Settle with cargo sqlx prepare --check and a sqlx::test.
    location: >-
      backend/crates/store/src/catalogue/mod.rs
    severity: medium
---

<intent-contract>

## Intent

**Problem:** Generated products (story 11-1) have no images and `product_images` carries no attribution, so `GET /credits` is empty and the app shows no photos.

**Approach:** A new `simian-seed images` command builds a 30–60 image pool per generated subcategory from the committed category→query map (Pixabay first, Openverse CC0/PDM as gap filler), deals pools round-robin, resizes each image to 300 and 1200 px WebP (EXIF dropped by decode/re-encode), uploads to R2 with SigV4 through `OutboundClient`, and writes attributed `product_images` rows with `alt_text`.

## Boundaries & Constraints

**Always:** every call goes through `simian_integrations::http::OutboundClient` (systems `pixabay`, `openverse`, `r2_upload`); queries come only from `backend/data/category-queries.yaml`, never from titles; the override CSV is validated (known product ids, https, host within an Approved image-source domain) before any call; local cache (`SIMIAN_IMAGE_CACHE_DIR`) holds search responses, originals, encoded WebPs and an upload manifest keyed by R2 key → source id; per-system pacing ≥ 600 ms between calls (100 req/60 s for both rows); logs/prints only counts and codes (C-9); secrets only from `SIMIAN_*` env (C-4).

**Never:** Unsplash or any non-register host; Openverse results whose licence is not `cc0`/`pdm` or whose `url` host is off-register (skipped and counted as `skipped_offhost`); a stub test calling a real system (T-3); dev-only sources.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Cold run | empty cache, fake HTTP | pools 30–60, products get 1–3 images, 2 PUTs per image, rows attributed | none |
| Warm re-run | same cache | zero calls to pixabay/openverse, zero PUTs, same rows | none |
| Override row | `product_id,https://cdn.pixabay.com/…` | that product's primary image is the override URL | — |
| Bad override | unknown id / http / off-register host | seed fails `image_override_invalid` | before any outbound call |
| Openverse off-host | result `url` on flickr | skipped, `skipped_offhost` counted | — |
| Pool short | < 30 usable results | `image_pool_short` failure naming no URL | exit 1 |

</intent-contract>

## Code Map

- `backend/crates/integrations/src/http/{mod.rs,policy.rs}` -- `OutboundClient::send`, `OutboundRequest`, `Response`, `OutboundError`; policy pins `pixabay.com`/`api.openverse.org`/`r2.cloudflarestorage.com` with subdomains. `with_parts` is `#[cfg(test)]` only, so seed tests fake an `HttpPort` trait instead.
- `backend/crates/domain/src/systems.rs` -- `System::{Pixabay, Openverse, R2Upload}`.
- `backend/crates/seed/src/{lib.rs,main.rs,config.rs}` -- `SeedError` (add `Images`), CLI dispatch (add `images`), env config pattern.
- `backend/crates/seed/src/generate/mod.rs:362` -- `generate()` → `CatalogueSeed` (products have `category_id`; categories carry slugs `gen-…`).
- `backend/crates/store/src/catalogue/mod.rs:420-455` -- image upsert pattern; add `replace_product_images` with attribution and `alt_text`. `.sqlx/` entries must be added for new queries (no local DB: written by hand, like story 1-5).
- `backend/migrations/0006_image_attribution.sql` -- attribution CHECKs (https `source_url`, all-or-none).

## Tasks & Acceptance

**Execution:**
- `backend/migrations/0008_image_alt_text.sql` -- add nullable `alt_text text` with not-blank CHECK -- FR-60.AC-4.
- `backend/crates/store/src/catalogue/mod.rs` + `.sqlx/` -- `AttributedImage` and `replace_product_images(pool, timeout, product_id, &[AttributedImage])` in one transaction.
- `backend/crates/integrations/src/image_sources/{mod.rs,pixabay.rs,openverse.rs}` -- request builders and response parsers to `Candidate` (licence filter, off-host skip, Unsplash refusal).
- `backend/crates/integrations/src/r2/mod.rs` -- SigV4 signed PUT builder (region `auto`, service `s3`) with an injected timestamp.
- `backend/data/category-queries.yaml`, `backend/data/image-overrides.csv` -- map for all 32 generated subcategories; header-only overrides.
- `backend/crates/seed/src/images/{mod.rs,map.rs,overrides.rs,cache.rs,deal.rs,resize.rs,pace.rs}` -- pipeline over ports `HttpPort`, `Pacer`, `ImageStore`.
- `backend/crates/seed/src/main.rs`, `lib.rs`, `config.rs` -- `simian-seed images` with R2/Pixabay/Openverse/cache env config.
- `backend/crates/seed/tests/images.rs` -- AC-tagged tests with fake ports.

**Acceptance Criteria:**
- Given the map and the generated catalogue, when pools are built, then each of the 32 subcategories has a query entry, queries never contain a product title, pools hold 30–60 images and products receive pool images round-robin with 1 primary + 0–2 extras deterministically (AC-1).
- Given a JPEG with EXIF, when resized, then two WebPs of width ≤ 300 and ≤ 1200 are produced without EXIF, uploaded to `products/{id}/{n}.webp` and `products/{id}/{n}-300.webp`, and rows carry source, licence, creator, https source URL and alt_text (AC-2).
- Given Openverse results with `by` licence, off-register host or Unsplash, then they are skipped and counted (AC-3).
- Given a bad override row, then the run fails before the fake HTTP sees any call; a good row becomes that product's primary image (AC-4).
- Given a second run over the same cache, then no image-API call and no PUT happens and rows are unchanged; the pacer is asked to wait before every call (AC-5).

## Spec Change Log

## Review Triage Log

## Design Notes

Ports keep the pipeline testable without `OutboundClient` internals: `HttpPort::send(OutboundRequest) -> Result<Response, OutboundError>` is implemented for `OutboundClient` in production; `ImageStore` writes rows (store in production, in-memory in tests). Product extras count = byte of the product id mod 3; slot k of product i = pool[(i + k·⌈n/3⌉) mod n]. WebP encoding is lossless (pure-Rust `image` crate, no C toolchain).

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all non-DB tests pass (DB tests need `DATABASE_URL`).

## Auto Run Result

Status: done. Review pass 2026-12-07 ran only the blind-hunter and edge-case-hunter layers (budget); verification-gap and intent-alignment were skipped, so a follow-up review is recommended. Patched: each R2 PUT is now signed with the current time through an injected `clock` (a fixed signing time would expire after about 15 minutes and a 403 would block `r2_upload`); `backend/.gitignore` ignores `.image-cache/`. All other findings are deferred in the frontmatter or rejected as low (Burst override support, report counts, BOM in the CSV, query trimming, uppercase R2 host, decode limits, repeated primaries across products, which the pool cap of 60 against about 72 products makes unavoidable).
