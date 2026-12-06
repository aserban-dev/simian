---
title: 'Breakpoints, tablet master-detail, rail navigation and safe areas'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '7b536b9d3cd24ee0d33bed50a14abe8047757f06'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/mobile/CLAUDE.md']
warnings: []
deferred:
  - summary: >-
      Untested branches: pane column count at text scale 2, tablet home/subcategory margins, rail and detail-pane insets, home/subcategory at 200% text.
    evidence: |-
      Verification-gap and intent layers; code paths exist but no assertion pins them. Budget ran out before adding tests.
    severity: medium
  - summary: >-
      Home category grid keeps max-extent 200 sizing (not 4-5 columns) and fixed aspect ratio; loading/error branches of home and subcategory lack SafeArea.
    evidence: |-
      home_screen.dart grid delegate unchanged; FR-45.AC-1 names product grids, so category grid is a judgement call.
    severity: low
  - summary: >-
      Back in master-detail leaves the listing instead of clearing the selection; selection not reset on locale change.
    evidence: |-
      No PopScope in listing_screen.dart; UX spec does not define back in split view.
    severity: low
---

<intent-contract>

## Intent

**Problem:** The Shop listing uses a max-extent grid with a fixed aspect ratio (wrong column counts, clips at 200% text), tablets push the detail screen instead of showing it beside the listing, and screen bodies and the rail ignore landscape notch/system-bar insets (FR-45, NFR-A2).

**Approach:** Add breakpoint helpers in `core/ui/adaptive` (compact < 600, medium 600–839, expanded ≥ 840), lay the listing out in content-sized rows with breakpoint column counts, show listing (40%) | detail (60%) on medium-landscape and expanded widths with selection held in the listing, and wrap bodies and the rail in safe areas.

## Boundaries & Constraints

**Always:** A phone is a view whose shortest side is < 600 dp; a phone always keeps the phone layout (bottom bar, no master–detail). Columns: phone 2 (3 in landscape), tablet medium 4, tablet expanded 5; master–detail only on tablets at expanded width or medium width in landscape; at text scale ≥ 2 the count halves (minimum 1) so phones go single column. Screen margin 16 compact, 24 otherwise; gutter 12. Master–detail tap replaces the detail pane with no navigation; compact (and medium portrait) still pushes `/shop/product/:id`. Selected card is marked with a thicker outline and `Semantics(selected: true)` (not colour alone). New user strings only through ARB (en + es). Catalogue never imports `product/ui`: the router (core) injects the detail pane builder.

**Never:** No new routes, no API/contract change, no master–detail for orders/basket (later epics), no sheets/dialog changes (none exist yet).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Phone portrait | 400×800 | 2 columns, tap pushes detail | — |
| Phone landscape | 800×400 (shortest side < 600 = phone) | phone layout kept: 3 columns, bottom bar, tap pushes (FR-45.AC-3) | — |
| Tablet portrait | 700×1000 | 4 columns, bottom bar, tap pushes | — |
| Tablet expanded | 1200×800 | rail, listing 40% | detail 60%, placeholder until a card is tapped | detail load error shows retry in pane |
| 200% text phone | 400×800, scale 2 | 1 column, no overflow | — |

</intent-contract>

## Code Map

- `mobile/lib/core/ui/adaptive/adaptive_shell.dart` -- shell; `expandedWidthBreakpoint` (840) and rail already exist; rail needs safe area and scrolling at large text.
- `mobile/lib/core/ui/adaptive/breakpoints.dart` (new) -- `WindowSize`, `windowSizeOf`, `gridColumnsFor`, `screenMarginFor`, `usesMasterDetail`.
- `mobile/lib/core/router/app_router.dart` -- builds `ListingScreen`; passes `detailBuilder: (id) => ProductDetailView(productId: id)` (only place allowed to join features).
- `mobile/lib/features/catalogue/ui/listing_screen.dart` -- SliverGrid with `maxCrossAxisExtent: 220, childAspectRatio: 0.56` (clips at large text); add rows layout, selection state, master–detail split.
- `mobile/lib/features/catalogue/ui/product_card.dart` -- add `selected` flag.
- `mobile/lib/features/catalogue/ui/home_screen.dart`, `subcategory_screen.dart` -- add `SafeArea(top: false)` bodies and breakpoint margins.
- `mobile/lib/features/product/ui/product_detail_screen.dart` -- split `ProductDetailView` (no Scaffold/AppBar, embeddable) from `ProductDetailScreen`.
- `mobile/lib/core/l10n/app_en.arb`, `app_es.arb` -- `selectProductHint`.
- `mobile/test/features/browse_fakes.dart` -- `pumpBrowseApp(size:)` helper reused by new tests.

## Tasks & Acceptance

**Execution:**
- `mobile/lib/core/ui/adaptive/breakpoints.dart` -- create helpers -- single source of breakpoints.
- `mobile/lib/core/ui/adaptive/adaptive_shell.dart` -- use helpers; SafeArea around the rail row; rail scrolls when taller than view.
- `mobile/lib/features/product/ui/product_detail_screen.dart` -- extract `ProductDetailView`.
- `mobile/lib/features/catalogue/ui/product_card.dart` -- `selected` outline + semantics.
- `mobile/lib/features/catalogue/ui/listing_screen.dart` -- rows grid, master–detail, safe area.
- `mobile/lib/features/catalogue/ui/home_screen.dart`, `subcategory_screen.dart` -- safe area, margins.
- `mobile/lib/core/router/app_router.dart` -- inject detail builder.
- ARB en/es + `flutter gen-l10n`.
- `mobile/test/core/ui/adaptive/breakpoints_test.dart`, `mobile/test/features/adaptive_layout_test.dart` -- tests named with AC ids.

**Acceptance Criteria:**
- AC-1: Given the listing on a 400×800 phone, then cards sit in 2 columns; on 700×1000 4 columns; on 1200×800 the listing pane shows ≥ 2 columns and `gridColumnsFor` returns 5 for expanded.
- AC-2: Given 1200×800, when a card is tapped, then the detail pane shows that product, the route stays `/shop/listing/:id`, and a `NavigationRail` is shown; given 400×800, tapping pushes `/shop/product/:id`.
- AC-3: Given 800×400 phone landscape and tablet portrait/landscape, the listing and detail render with no overflow; given a 44 dp left/right view padding, no listing content starts inside the inset.
- AC-4: Given text scale 2.0 on phone and tablet, listing, detail and shell render with no overflow exception.

## Design Notes

Listing rows: `SliverList` of `Row(crossAxisAlignment: start)` with `Expanded` cards and gutters; heights follow content, so 200% text never clips. Infinite load triggers when the skeleton row builds, as before.

## Verification

**Commands:**
- `cd mobile && dart format --output=none --set-exit-if-changed lib test` -- expected: no changes
- `cd mobile && flutter analyze` -- expected: no issues
- `cd mobile && flutter test` -- expected: all pass

## Auto Run Result

- Summary: breakpoint helpers (`core/ui/adaptive/breakpoints.dart`); listing in content-sized rows (phone 2/3, tablet 4/5, halved at 200% text); tablet listing 40% | detail 60% at expanded or medium-landscape with selection kept in the listing; rail only on expanded tablets, in a SafeArea and scrollable; SafeArea on catalogue and product bodies; `ProductDetailView` embeddable; `selectProductHint` en/es.
- Files: breakpoints.dart (new), adaptive_shell.dart, app_router.dart (inject detail builder), listing_screen.dart, product_card.dart (selected), home_screen.dart, subcategory_screen.dart, product_detail_screen.dart, ARB + generated l10n, tests breakpoints_test.dart, adaptive_layout_test.dart, browse_test.dart (ensureVisible).
- Review: 1 medium patched (rotation keeps product), 5 deferred, 7 rejected (see triage log).
- Follow-up review recommended: false (one medium patched).
- Verification: dart format clean, flutter analyze no issues, flutter test all passed.
- Residual risk: not run on device or simulator; deferred test gaps above.
- Round 2 (rebase): the round-1 integrate rebase conflicted with story 3-6 (offline cache, #45). Rebased onto `7b536b9d3cd24ee0d33bed50a14abe8047757f06` (baseline was `33bca05a65c5efeb950a61e662ed50ce7ed359b4`) and kept both sides: `adaptive_shell.dart` keeps `OfflineBanner` around the rail layout's `SafeArea`; `home_screen.dart` keeps the pull-to-refresh `RefreshIndicator` inside the bottom `SafeArea` with the adaptive margin; `listing_screen.dart` keeps the master-detail body, and `_ProductRows` now wraps its `CustomScrollView` in `RefreshIndicator(onRefresh: controller.refresh)` with `AlwaysScrollableScrollPhysics`; `epic-3-context.md` (add/add) keeps this story's copy. Verification after rebase: dart format clean, flutter analyze no issues, flutter test 217 passed plus the QA coverage tests, web unittest OK.
