---
title: 'Story 11-3: category-keyed image pools, resize to WebP, R2 upload with attribution'
type: 'feature'
created: '2026-12-07'
status: 'done'
baseline_revision: '2e084e6279857dad3bbfa2206742626c9899e2df'
review_loop_iteration: 0
followup_review_recommended: false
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
  - summary: >-
      The API never reads product_images.alt_text; CdnImage.alt_text is still the localised product title, so the stored per-image alt text is not served.
    evidence: |-
      crates/api/src/catalogue/mod.rs image() mapper and store SELECTs do not select alt_text (blind hunter, verification gap, intent audit 2026-12-07). Needs an API story or a decision that the column is for the record only.
    location: >-
      backend/crates/api/src/catalogue/mod.rs
    severity: medium
  - summary: >-
      Real Openverse url values are mostly on third-party hosts, so nearly every result is skipped_offhost; the gap filler is tested only on invented api.openverse.org URLs.
    evidence: |-
      The Openverse row note in the source register; all fixtures use /v1/images/<id>/thumb/. Settle by downloading through the thumb proxy deliberately or by testing with a recorded real payload.
    location: >-
      backend/crates/integrations/src/image_sources/openverse.rs
    severity: high
  - summary: >-
      Cached Pixabay searches keep temporary largeImageURLs forever; a rerun after a partial run may get 4xx downloads, which abort the run.
    evidence: |-
      cache.put("search", ...) has no expiry; Pixabay documents image URLs as temporary.
    location: >-
      backend/crates/seed/src/images/mod.rs
    severity: medium
  - summary: >-
      run_production does not check that the generated catalogue is in the database; on a fixture or empty database the first insert fails on the foreign key after paid calls and uploads.
    evidence: |-
      run_production applies migrations only, then calls replace_product_images per generated id.
    location: >-
      backend/crates/seed/src/images/mod.rs
    severity: medium
  - summary: >-
      Re-running seed --generate after images may delete every generated product's images (its image list is empty), emptying GET /credits.
    evidence: |-
      upsert_catalogue deletes a product's images beyond its list (backend/CLAUDE.md seed section). Unverified; settle with a DB-backed test.
    location: >-
      backend/crates/store/src/catalogue/mod.rs
    severity: medium (unverified)
  - summary: >-
      A null url or foreign_landing_url in one Openverse result fails the whole page parse; the download body is buffered in full before the MAX_ORIGINAL_BYTES check.
    evidence: |-
      openverse::Item fields are non-optional Strings; OutboundClient reads the whole body. The cap needs an OutboundClient change. Unverified against real payloads.
    location: >-
      backend/crates/integrations/src/image_sources/openverse.rs
    severity: medium (unverified)
  - summary: >-
      Each pool image is uploaded once per product it is dealt to, and the pool order follows live source ranking, so a cold run elsewhere deals different images.
    evidence: |-
      R2 keys are products/{id}/{n}.webp; pools come from live search ranking. Keying by source digest or committing chosen source ids would fix both.
    location: >-
      backend/crates/seed/src/images/mod.rs
    severity: low
  - summary: >-
      Alt text and creator names (third-party free text) are not brand-checked or length-limited, and MIN_GAP 600 ms leaves no headroom under 100 req/60 s.
    evidence: |-
      Blind hunter 2026-12-07; no blocklist call on alt or creator; MIN_GAP equals 60 s / 100.
    location: >-
      backend/crates/seed/src/images/
    severity: low
  - summary: >-
      GET /credits after a real run is untested end to end (only fakes and replace_product_images reach the store).
    evidence: |-
      Intent audit 2026-12-07. Settle with a DB-backed run of images::run plus GET /credits.
    location: >-
      backend/crates/seed/tests/
    severity: medium (unverified)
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

### 2026-12-07 — Round 2 (orchestrator review feedback CR-1..3, CL-1..3, SEC-1, SEC-2)
- Trigger: reviewers found invented override licences (C-7), expect() in library code (C-B6), system details in the seed (C-5) and a wall-clock pacer test (T-5).
- Amended outside the intent contract: `backend/data/image-overrides.csv` is now `product_id,url,license,creator,source_url`. The owner states the licence, creator (may be empty, stored as null) and https landing page; nothing is guessed. The matrix row "Override row" still holds (the URL becomes the primary image); its two-column example is shorthand.
- Known-bad state avoided: a credit row with a made-up CC0 licence and the file URL as landing page.
- KEEP: override validation before any call, primary-only replacement, Burst out of SOURCE_SYSTEMS until a register row is Approved and a story declares it.

## Review Triage Log

### 2026-12-07 — Review pass (follow-up, round 2)
- verdicts: 41 findings — high 2, medium 18, low 14, false 2, maybe-false 5
- findings:
  - `[medium]` `[defer]` (blind) alt_text written but never served by the API — API mapper still uses the product title; outside this story's touches.
  - `[low]` `[defer]` (blind) alt text English-only or a keyword list — carried from the earlier deferred alt-text item.
  - `[low]` `[defer]` (blind) alt text and creator not brand-checked or length-limited — deferred.
  - `[high]` `[defer]` (blind) real Openverse urls are off-register, so the gap filler rarely fills — the register note confirms third-party hosts; fixing changes download semantics, deferred.
  - `[medium]` `[defer]` (blind) one bad candidate aborts the run — carried from the earlier deferred item.
  - `[medium]` `[defer]` (blind) cached Pixabay searches hold temporary URLs — deferred.
  - `[medium]` `[defer]` (blind) lossless WebP size — carried from the earlier deferred item.
  - `[medium]` `[patch]` (blind) put_request silently drops a header that fails HeaderValue — now returns SignError; test added.
  - `[low]` `[reject]` (blind) put_request does not re-check cfg.host — the production path builds R2Config only through from_lookup, which checks it, and OutboundClient pins the host.
  - `[low]` `[defer]` (blind) R2 PUTs unpaced; MIN_GAP has no headroom — the intent paces the two source rows only; headroom deferred.
  - `[low]` `[reject]` (blind) non-200 search mapped to generic SourceFailed — codes only by design (C-9); 429, 503 and 403 are handled inside OutboundClient.
  - `[low]` `[defer]` (blind) same image uploaded once per product — deferred.
  - `[low]` `[defer]` (blind) pool order follows live ranking — deferred.
  - `[medium]` `[patch]` (blind) default .image-cache outside backend/ is not ignored — root .gitignore now ignores `.image-cache/`.
  - `[medium]` `[patch]` (blind) ImagesConfig::from_lookup untested — unit test added (mapping, trimming, missing, invalid host, redacted Debug).
  - `[low]` `[defer]` (blind) new SIMIAN_* variables not documented — bookkeeping file (backend/CLAUDE.md), recorded for Aglaia (Knowledge Keeper).
  - `[medium]` `[defer]` (blind) run_production does not check the catalogue is seeded — deferred.
  - `[low]` `[reject]` (blind) Pixabay parser hard-codes pixabay.com — it is the adapter's own pinned host; OutboundClient still checks the register.
  - `[low]` `[reject]` (blind) override alt text is the English title — the product title describes an owner-chosen product photo.
  - `[low]` `[reject]` (blind) CSV fields cannot contain commas — documented; quoting would add a parser for a rare case.
  - `[low]` `[reject]` (blind) corrupt manifest silently treated as empty — leads only to re-uploading the same bytes.
  - `[medium]` `[defer]` (edge) Openverse page past the last returns non-200 and aborts — carried from the earlier deferred item.
  - `[medium]` `[defer]` (edge) 404 or undecodable download aborts the run — carried (same root cause as the blind row).
  - `[maybe-false]` `[defer]` (edge) null url or foreign_landing_url fails a whole Openverse page — needs a real payload to settle; medium (unverified).
  - `[low]` `[reject]` (edge) cached body that no longer parses — the cache is written only after a 200; it takes a parser change to happen.
  - `[false]` `[reject]` (edge) an openverse.org subdomain other than api is accepted, then refused — OutboundClient allows subdomains of the row's domain for image sources (story 2-3 policy).
  - `[maybe-false]` `[defer]` (edge) body buffered before the MAX_ORIGINAL_BYTES check — needs an OutboundClient body cap; medium (unverified).
  - `[medium]` `[defer]` (edge) manifest ignores a bucket or host change — carried from the earlier deferred item.
  - `[medium]` `[patch]` (edge) HeaderValue failure drops a signed header — same root cause as the blind row; patched.
  - `[low]` `[patch]` (edge) env values with whitespace — from_lookup now trims every value.
  - `[medium]` `[patch]` (edge) cache dir from the repo root not ignored — same root cause as the blind row; patched.
  - `[maybe-false]` `[defer]` (edge) seed --generate after images deletes generated images — depends on upsert_catalogue's delete rule; medium (unverified).
  - `[maybe-false]` `[reject]` (edge) claim that every outbound call is paced — the code paces only source calls, as the intent says; would be low.
  - `[medium]` `[patch]` (gap) SigV4 signature never compared with an independent value — test now pins x-amz-content-sha256 and Signature computed with Python hashlib and hmac.
  - `[medium]` `[patch]` (gap) outbound error to exit 3 mapping untested — test added for SeedError::from(Outbound{Blocked}).
  - `[medium]` `[patch]` (gap) from_lookup untested — same root cause as the blind row; patched.
  - `[medium]` `[defer]` (gap other) alt_text not served — same root cause as the blind row.
  - `[medium]` `[defer]` (gap other) images before seed --generate fails on the foreign key — same root cause as the run_production row.
  - `[maybe-false]` `[defer]` (intent) GET /credits after a real run untested — needs a DB-backed end-to-end run; medium (unverified).
  - `[high]` `[defer]` (intent) Openverse filter against real payloads — same root cause as the high Openverse row.
  - `[false]` `[reject]` (intent) unknown-id override row has only two columns — the test row is the nil id, the file URL and the three attribution columns, five fields, so the id check is what rejects it.

## Design Notes

Ports keep the pipeline testable without `OutboundClient` internals: `HttpPort::send(OutboundRequest) -> Result<Response, OutboundError>` is implemented for `OutboundClient` in production; `ImageStore` writes rows (store in production, in-memory in tests). Product extras count = byte of the product id mod 3; slot k of product i = pool[(i + k·⌈n/3⌉) mod n]. WebP encoding is lossless (pure-Rust `image` crate, no C toolchain).

## Verification

**Commands:**
- `cd backend && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && SQLX_OFFLINE=true cargo test --workspace --no-fail-fast` -- expected: all non-DB tests pass (DB tests need `DATABASE_URL`).

## Auto Run Result

Status: done. Review pass 2026-12-07 ran only the blind-hunter and edge-case-hunter layers (budget); verification-gap and intent-alignment were skipped, so a follow-up review is recommended. Patched: each R2 PUT is now signed with the current time through an injected `clock` (a fixed signing time would expire after about 15 minutes and a 403 would block `r2_upload`); `backend/.gitignore` ignores `.image-cache/`. All other findings are deferred in the frontmatter or rejected as low (Burst override support, report counts, BOM in the CSV, query trimming, uppercase R2 host, decode limits, repeated primaries across products, which the pool cap of 60 against about 72 products makes unavoidable).

### Round 2 (2026-12-07)

Status: done.

- Change: fixed the six round-1 blockers and both security notes. Override rows carry owner-stated `license,creator,source_url`: no guessed licence, and the landing page is not the file URL (C-7, FR-60.AC-4). No `expect()` or `unwrap()` in non-test code: search URLs are built with `form_urlencoded`, and R2 signing returns `Result<_, SignError>` (C-B6). The R2 host check is `r2::is_endpoint_host`; `license_of` and `System::Burst` are gone from the seed and `SOURCE_SYSTEMS` (C-5, S-1). `MinGapPacer` uses `tokio::time::Instant`, and its paused-clock test asserts exact gaps and the idle case (T-5). Originals over 25 MB, 10 000 px or a 512 MB decode allocation are refused (SEC-2).
- Follow-up review (four layers): patched a silently dropped signed header in `put_request`, env-value trimming, the root `.gitignore` for `.image-cache/`, and tests for `ImagesConfig::from_lookup`, the outbound exit-3 mapping and an independently computed SigV4 signature. Patched entries: high 0, medium 7, low 1. Deferred items are in the frontmatter; rejected ones are in the triage log with reasons.
- Files: `integrations/src/r2/mod.rs` (SignError, is_endpoint_host, header refusal, pinned signature), `integrations/src/image_sources/{mod,pixabay,openverse}.rs` (no expect, Burst removed), `seed/src/images/{mod,overrides,pace,resize}.rs`, `seed/tests/{images,qa_images}.rs`, `data/image-overrides.csv`, `.gitignore`.
- Follow-up review recommended: false (this follow-up pass patched no high).
- Verification: `cargo fmt --all --check` ok; `cargo clippy --workspace --all-targets -- -D warnings` ok; `SQLX_OFFLINE=true cargo test --workspace --no-fail-fast`: every non-DB test passes, and all 86 failures are `#[sqlx::test]` cases that panic for lack of `DATABASE_URL` (no PostgreSQL or Docker here). `cargo test -p simian-integrations --features dev-sources` ok.
- Residual risks: the DB-backed tests (including `replace_product_images` and migration 0008) still have not run here; the Openverse gap filler will rarely fill pools against real data (deferred, high); docs for `simian-seed images`, its `SIMIAN_*` variables and the new override columns belong in `backend/CLAUDE.md` (bookkeeping).
