---
title: 'Mobile browse: home category grid, infinite listing and product detail with cached images'
type: 'feature'
created: '2026-12-06'
status: 'in-review'
baseline_revision: 'a4f9a5c1c7d4899312338a7e531ae2d248a10a62'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/mobile/CLAUDE.md']
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** The Shop tab is a placeholder; a guest cannot see categories, listings or products although the contract client (1-3) and theme (1-7) exist.

**Approach:** Wire the generated `simian_api` client into `core/api`, add a `catalogue` feature (home grid, subcategory list, infinite listing with cards) and a `product` feature (detail with carousel), using cached CDN images and EUR display from `*_eur_minor`.

## Boundaries & Constraints

**Always:** strings only in ARB (en + es); every image has a semantic label from `alt_text`; one Semantics node per card; `null` rating shows "No ratings yet" (C-7); money stays `int` minor units until formatted for display; lists use `thumbnail_path`, carousel uses `detail_path`; image URL = `SIMIAN_CDN_BASE_URL` + path; `lang` = device language when `en`/`es`, else `en`.

**Never:** no sign-in prompt; no Drift catalogue persistence (not in ACs); no reviews list, add-to-basket or wishlist (later stories); no currency conversion (3-3); no edits to generated `simian_api` code; no network in tests (T-3).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Grid | `GET /categories` 8 items | 8 tiles, localised names + images | — |
| Drill-down | tap category with children | subcategory list; tap leaf → listing | — |
| Leaf top category | tap category with no children | listing directly | — |
| Paging | page 1 `next_cursor=c1`, page 2 `next_cursor=null` | all items once, then "That's everything" | duplicate ids dropped |
| Loading | page request pending | skeleton cards | — |
| Load failure | API error | error message + Retry | retry reloads |
| Discount | `original_price_eur_minor` + `discount_percentage` set | struck original + "-20%" | — |
| No ratings | `rating_count=0`, avg `null` | "No ratings yet" | — |
| Image fails | cache manager error | fallback icon, rest renders | — |
| Carousel | 4 images, swipe once | label "2 of 4" | — |

</intent-contract>

## Code Map

- `mobile/packages/simian_api/` -- generated dart-dio client: `SimianApi(dio:, basePathOverride:)`, `DefaultApi.listCategories(lang)`, `listProducts(category, cursor, lang)`, `getProduct(id, lang)`; models `Category{id,name,image,children}`, `Subcategory`, `CdnImage{thumbnailPath,detailPath,altText}`, `ProductSummary`, `ProductPage{items,nextCursor}`, `ProductDetail{description,images,...}`. Read-only.
- `mobile/lib/core/api/api_base_url.dart` -- `apiBaseUrlProvider`; add client and CDN providers beside it.
- `mobile/lib/core/config/app_config.dart` -- `appConfigProvider` (`cdnBaseUrl`, `apiBaseUrl`); throws unless overridden.
- `mobile/lib/core/router/app_router.dart` -- `buildRouter()` shell; Shop branch currently `PlaceholderTab`.
- `mobile/lib/core/l10n/app_en.arb`, `app_es.arb` -- add keys, then `flutter gen-l10n`.
- `mobile/lib/core/ui/theme/` -- `context.palette`, `simian_tokens.dart`, `textTheme.price`.
- `mobile/lib/core/ui/adaptive/adaptive_widgets.dart` -- `AdaptiveProgressIndicator`.
- `mobile/test/app_test.dart` -- pumps `SimianApp` with no overrides; must override the API client once Shop shows real data.
- `mobile/test/core/l10n/hard_coded_strings_test.dart` -- scans `lib/` for literals in `Text(` / `label:` etc.

## Tasks & Acceptance

**Execution:**
- `mobile/pubspec.yaml` -- add `simian_api` (path), `dio`, `built_collection`, `cached_network_image`; resolve with `flutter pub get --offline` -- client and disk image cache.
- `mobile/lib/core/api/simian_client.dart` -- `dioProvider`, `defaultApiProvider`, `apiLangFor(Locale)`, `cdnUrlProvider`/`cdnImageUrl(base, path)`, `imageCacheManagerProvider`, and `CdnImageView` (CachedNetworkImage with placeholder, error fallback, `alt_text` semantics) -- shared API and image plumbing.
- `mobile/lib/features/catalogue/data/catalogue_repository.dart` -- categories and product pages via `DefaultApi`.
- `mobile/lib/features/catalogue/domain/` -- `formatEurMinor`, listing state/controller (cursor paging, dedupe, done flag, error).
- `mobile/lib/features/catalogue/ui/` -- `HomeScreen` (grid), `SubcategoryScreen`, `ListingScreen` (infinite grid, skeletons, end marker), `ProductCard` (single Semantics node), price/rating widgets.
- `mobile/lib/features/product/{data,ui}/` -- product repository and `ProductDetailScreen` (PageView carousel with "n of m", name, description, price, rating).
- `mobile/lib/core/router/app_router.dart` -- Shop routes `/shop`, `/shop/category/:id`, `/shop/listing/:id`, `/shop/product/:id`.
- `mobile/lib/core/l10n/*.arb` -- browse strings (en/es).
- `mobile/test/features/**`, `mobile/test/app_test.dart` -- tests with a fake Dio adapter and fake cache manager, named by AC id.

**Acceptance Criteria:**
- AC-1: Given a fresh launch with a fake API, when the app opens, then `/shop` shows 8 category tiles with names and images and no sign-in UI.
- AC-2: Given a category with children, when tapped, then subcategories show; when a leaf is tapped, then the listing loads pages until `next_cursor` is null, shows skeletons while loading, and ends with "That's everything"; no product appears twice.
- AC-3: Given a discounted product, when its card renders, then it shows image, title, price, struck original, discount and rating, and exposes one semantics label containing them.
- AC-4: Given a product with 4 images, when detail opens and the user swipes, then the label goes "1 of 4" → "2 of 4"; name, description, price and rating show.
- AC-5: Given an image, then lists request `thumbnail_path` and the carousel `detail_path` on the CDN base; while loading a placeholder shows, on failure a fallback shows; its semantic label is `alt_text`; images go through a disk cache manager.
- AC-6: Given `price_eur_minor=1999`, when shown in `en`, then "€19.99"; in `es`, "19,99 €".

## Spec Change Log

## Review Triage Log

## Design Notes

Infinite scroll: the controller's `loadMore()` is a no-op while loading or done; the grid's trailing skeleton items schedule `loadMore()` in a post-frame callback, so short pages keep loading until the viewport is filled. Product feature imports only `features/catalogue/domain` (price formatting), never its `data`/`ui` (C-M2).

## Verification

**Commands:**
- `cd mobile && dart format --set-exit-if-changed .` -- expected: no changes
- `cd mobile && flutter analyze` -- expected: No issues found
- `cd mobile && flutter test` -- expected: all pass

## Auto Run Result

Status: in-review
Implementation committed and verified: `dart format --output=none --set-exit-if-changed lib test` clean, `flutter analyze` no issues, `flutter test` 155 passed. Every I/O matrix row has a passing test.
Step-04 review layers were not run: the session's USD budget ($5) could not cover them after implementation. The orchestrator's stage-7 review (Filofteia (Code Reviewer), Veronel (Security & Compliance)) is the next check.
Known risks: Android release manifest lacks `INTERNET` (pre-existing pitfall); `cached_network_image` native plugins not yet through a Gradle/pod build; price/rating display duplicated between catalogue and product UI (C-M2 forbids cross-feature UI imports); `packages/simian_api/**` excluded from analysis because the generated client has unused imports, and running `dart format .` over it would rewrite generated code (C-M3).
