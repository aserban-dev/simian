---
title: 'Story 3-4: Search screen, filter and sort sheet, active-filter chips'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: 'd287406778dceb142fd30dedd406ab7cb773b4dd'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/mobile/CLAUDE.md']
warnings: ['oversized']
deferred:
  - summary: >-
      The filter sheet requests a preview page on every price keystroke, with no debounce.
    evidence: |-
      Each draft change creates a new resultPreviewProvider key, so it sends GET /products and writes a cache_entries row; the label flickers back to "Show results" while each request loads.
    location: >-
      mobile/lib/features/catalogue/ui/filter_sheet.dart
    severity: medium
  - summary: >-
      A zero-result search listing has no pull to refresh.
    evidence: |-
      The empty-state branch replaces _ProductRows and so drops its RefreshIndicator; a cached empty page stays until the 24 h TTL ends.
    location: >-
      mobile/lib/features/catalogue/ui/listing_screen.dart
    severity: low
  - summary: >-
      Recent searches live in a catalogue-scope cache_entries row.
    evidence: |-
      Nothing evicts cache_entries yet. A future catalogue cache purge would also delete the recents; they may belong in the user scope.
    location: >-
      mobile/lib/features/search/data/recent_searches_repository.dart
    severity: low
---

<intent-contract>

## Intent

**Problem:** The app can browse categories but a guest cannot search, filter or sort, although `GET /products` serves `q`, `category`, `min/max_price_minor` + `currency`, `min_rating` and `sort` (story 3-2).

**Approach:** A Home search field opens a Search screen (recent queries stored on the device). Submitting opens the catalogue listing driven by a `ListingQuery` (q + filters + sort). The listing gets a toolbar ("Filter" with active count, "Sort: …"), a filter sheet (category tree, price fields in the active currency, rating chips Any/3★+/4★+, "Show N results", "Clear all"), removable active-filter chips, and the search empty state on no results.

## Boundaries & Constraints

**Always:** C-M2 layout (search feature never imports catalogue `data`/`ui`; the router glues them); strings only in ARB (en + es), semantic labels (C-M4); money stays `int` minor units (C-6); recent queries only on the device, written by a repository through `CacheStore` (C-M2, no Drift schema change); every request carries `lang`; the price bounds are sent with `currency`.

**Never:** no contract or backend change; no currency preference UI (story 3-5: active currency is EUR until then); no rate multiplication outside `core/currency`; no relevance sort (contract has none; default `newest` is omitted from the request).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Submit query | "lamp" | saved first in recents (deduped, max 10), listing requests `q=lamp` | blank query ignored |
| Rating 4★+ applied | sheet → 4★+ → Show | request `min_rating=4`, chip "4★ & up", Filter badge 1 | — |
| Price 10–50 | fields "10","50" | `min_price_minor=1000&max_price_minor=5000&currency=EUR` | non-digits rejected by input; min > max disables Show |
| Remove chip | tap chip ✕ | that filter cleared, listing reloads | — |
| No results | page with 0 items, no cursor | `EmptyState(noSearchResults)`; action clears filters | — |
| Preview count | draft changes | "Show N results" (N = first page size, "N+" when `next_cursor`) | preview failure → "Show results" |

</intent-contract>

## Code Map

- `mobile/lib/features/catalogue/data/catalogue_repository.dart` -- `productPage` (cacheThenNetwork, key `products:$categoryId:$lang:$cursor`), `listingControllerProvider` family keyed by `ListingKey` record; generalise to `ListingQuery`, keep the category-only cache key.
- `mobile/lib/features/catalogue/domain/listing_controller.dart` -- paging controller, reused unchanged.
- `mobile/lib/features/catalogue/ui/listing_screen.dart` -- listing grid + master–detail; add toolbar, chips, sheet, empty state; state holds the current `ListingQuery`.
- `mobile/lib/features/catalogue/ui/home_screen.dart` -- add the search field above the grid.
- `mobile/lib/core/router/app_router.dart` -- add `/shop/search` and `/shop/results?q=`.
- `mobile/lib/core/ui/states/empty_state.dart` -- `EmptyStateKind.noSearchResults` exists (reuse).
- `mobile/lib/core/store/cache_then_network.dart` -- `CacheStore.read/put`, `cacheStoreProvider`, `clockProvider`.
- `mobile/lib/features/catalogue/domain/money.dart` -- `formatEurMinor` for price chips.
- `mobile/test/features/browse_fakes.dart` -- `pumpBrowseApp`, `FakeApiAdapter`, `defaultHandler`.

## Tasks & Acceptance

**Execution:**
- `mobile/lib/features/catalogue/domain/listing_query.dart` -- `ListingQuery` value class (==, cacheKey, activeFilterCount, clear helpers) + `RatingFilter`.
- `mobile/lib/features/catalogue/data/catalogue_repository.dart` -- query-driven `productPage`, provider keyed by `(query, lang)`.
- `mobile/lib/features/catalogue/ui/filter_sheet.dart`, `listing_toolbar.dart` -- sheet, sort sheet, chips.
- `mobile/lib/features/catalogue/ui/listing_screen.dart`, `home_screen.dart` -- wire them.
- `mobile/lib/features/search/{data,ui}/` -- `RecentSearchesRepository`, `SearchScreen`.
- `mobile/lib/core/l10n/app_{en,es}.arb` -- new strings; `flutter gen-l10n`.
- tests under `mobile/test/features/search/` and `mobile/test/features/catalogue/`.

**Acceptance Criteria:**
- AC-1: Given Home, when the search field is tapped, then the Search screen shows recent queries; when a query is submitted, then the results listing requests `q` and the query is stored on the device first.
- AC-2: Given a listing, when Filter is tapped, then the sheet shows the category tree (current category selected), price fields in EUR, rating chips, "Show N results" and "Clear all"; applying sends the filters; Sort changes `sort`.
- AC-3: Given active filters, then each shows as a removable chip; given no results, then the search empty state shows.

## Design Notes

No total count exists in `ProductPage`; "Show N results" previews the first page of the draft query (N, or N+ when more pages exist). Price fields take whole currency units; the slider of UX-DR is left out (no price bounds in the contract to scale it). Category is a filter like any other: "Clear all" also clears a category that came from the route.

## Verification

**Commands:**
- `dart format --output=none --set-exit-if-changed lib test tool` (from `mobile/`) -- no changes
- `flutter analyze` -- no issues
- `flutter test` -- all pass

## Review Triage Log

### 2026-12-06 — Review pass

Layers run: blind-hunter and edge-case-hunter. Skipped: verification-gap and intent-alignment, because round 1 hit the 1800 s step timeout.

- verdicts: 26 findings — high 0, medium 4, low 9, false 3, maybe-false 0, plus 10 that duplicate other rows
- findings:
  - `[medium]` `patch` Title used `widget.categoryId`, so it went stale after the category filter changed (blind and edge) — the title now uses the selected `_query.categoryId`.
  - `[medium]` `patch` A plain category listing with 0 products showed the search empty state; with no filters, its action did nothing (blind and edge, 3 rows) — the empty state now shows only when searching or filtered; with no filters, the action pops back to Search.
  - `[low]` `patch` A blank `/shop/results?q=` sent an empty `q` (blind and edge) — the router trims a blank `q` to null.
  - `[low]` `patch` Recent-search rows had no semantic label (found in self-review) — wrapped in `Semantics(button, label: searchRecentTapLabel)`.
  - `[medium]` `defer` No debounce on the preview request per keystroke (blind and edge) — deferred.
  - `[low]` `defer` The empty state has no pull to refresh (blind and edge) — deferred.
  - `[low]` `defer` Recents are stored in a catalogue-scope row (blind) — deferred; nothing evicts that row yet.
  - `[low]` `reject` Price chips use `formatEurMinor` while the sheet uses `query.currency` — currency is always EUR until story 3-5 wires it.
  - `[false]` `reject` `lo * _minorPerUnit` may trip the rate lint — the full suite, rate_use_lint_test included, passes.
  - `[low]` `reject` The read-only Home search field is announced as a text field — this is still a correct affordance (it opens search), and a fix would add complexity.
  - `[low]` `reject` Test gaps (preview count, Clear all, es strings, exact cache keys, no catalogue test folder) — the ACs' surfaces are covered by widget tests; more tests are optional.
  - `[low]` `reject` Redundant `ensureVisible` in adaptive_layout_test — harmless.
  - `[low]` `reject` The selected category option sets no `checked` flag — `selected: true` is announced.
  - `[false]` `reject` The spec status is in-progress — that is a workflow state, and it is updated now.
  - `[maybe-false]` `reject` `ListingScreen` does not update `_query` in `didUpdateWidget` — go_router builds a new page per location (`push`), so the state is not reused with new params.
  - `[low]` `reject` Sheet opened while categories are loading shows only "All categories" — the categories are already cached from Home on every path into a listing.
  - `[low]` `reject` A double submit pushes two results pages — this is a rare race, and a fix would add state.
  - `[false]` `reject` A late initial `load()` overwrites newer recents — the load reads a local in-memory DB and finishes before user input in practice; the cost would be stale display only.

## Auto Run Result

Status: done

- Summary: Home has a search field that opens `/shop/search` (recent queries kept on the device, at most 10, deduped). Submitting saves the query, then opens `/shop/results?q=`. Every listing has a toolbar with "Filter (n)" and "Sort: …". The filter sheet has the category tree, price fields in EUR, rating chips, "Show N results" or "N+" from a first-page preview, and "Clear all". Removable active-filter chips sit above the results, and the search empty state shows when nothing matches.
- Files: `catalogue/domain/listing_query.dart` (new query value), `catalogue/data/catalogue_repository.dart` (query-driven `productPage` and the preview provider), `catalogue/ui/{filter_sheet,listing_toolbar,listing_screen,home_screen}.dart`, `search/{data/recent_searches_repository,ui/search_screen}.dart`, `core/router/app_router.dart` (search and results routes), ARB en/es plus the generated l10n, and tests (`test/features/search/search_filter_test.dart`; the adaptive tests now scroll to targets below the new header).
- Review: 4 patches applied (2 medium, 2 low), 3 deferred, the rest rejected with reasons in the triage log.
- Follow-up review recommended: false (patched: 0 high, 2 medium entries in 1 root-cause group each; no named unverified risk).
- Verification: `dart format --set-exit-if-changed` clean; `flutter analyze` no issues; `flutter test` all passed (416 tests, re-run after the review patches).
- Residual risks: the preview request has no debounce; not yet run on a device; the mobile/CLAUDE.md shop routes and catalogue notes need `/shop/search` and `/shop/results?q=` (Aglaia (Knowledge Keeper) bookkeeping).
- Round 3 (rebase fix): rebased onto `origin/main` (story 3-5). ARB conflicts resolved by keeping both sides (3-5's language and currency keys and this story's search and filter keys); `app_localizations*.dart` regenerated with `flutter gen-l10n`. Follow-up fixes: the price filter now uses the active display currency (the listing query takes `displayCurrencyProvider` while it has no price bounds; FR-15.AC-4), the chips format bounds in the query's currency with no conversion through the new `formatMinorIn` in `core/currency/money_format.dart` (C-6; `formatEurMinor` was removed by 3-5), and `filterShowCount` was reworded (`Show {count, plural, …}`) so 3-5's ARB placeholder check passes. `flutter analyze` clean, `flutter test` 446 passed.
- Docs for Aglaia (Knowledge Keeper): mobile/CLAUDE.md should name `formatMinorIn` (formats an amount already in a currency, no conversion) beside `formatPrice`.
