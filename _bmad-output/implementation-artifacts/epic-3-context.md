# Epic 3 Context: Shopping as a guest: search, currency, language, offline and polish

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A guest searches, filters and sorts the catalogue in their own language and currency, keeps browsing what they saw with no connection, and never meets a raw error or a dead end. The app also uses tablet and landscape space well. The epic turns the Epic 1 walking skeleton into a polished guest shopping experience. Everything here works without an account and contacts no new external system.

## Stories

- Story 3.1: Search, filter, sort and currencies contract
- Story 3.2: Search, filters and sort on the API
- Story 3.3: Currency service on both sides
- Story 3.4: Mobile search, filters and sort
- Story 3.5: Language and currency preferences
- Story 3.6: Offline cache and banner
- Story 3.7: Error mapping, empty states and loading states
- Story 3.8: Adaptive tablet and landscape layout

## Requirements & Constraints

- **Search:** full-text search over title and description. A word in either field finds the product. Search combines with filters and sort, and no matches shows the search empty state. Over 5,000 products, search answers at p95 ≤ 500 ms using database FTS only (no external search service).
- **Filters:** category (including descendants), price range in the active currency (every result's display price lies inside it), and minimum rating. All filters clear in one action.
- **Sort:** price ascending, price descending, rating and newest. Each order is correct across page boundaries, with a stable tie-break.
- **Currency:** prices are stored once in EUR. The default currency follows the device region (ES → EUR, US → USD, unmapped → USD). v1 supports EUR, USD and GBP. Prices are rounded to the minor unit and charm endings are not re-applied. All conversion goes through one service per side with phase-1 hardcoded rates, and a live source must be able to replace them without changing callers. Tip prices never pass through it.
- **Language:** the app uses the device language if supported, otherwise English. v1 ships English and Spanish, and the Spanish ARB must be complete. A guest's language and currency overrides are stored on the device, apply immediately without restart, and reprice every visible price.
- **Offline:** cache-then-network. Cached data shows at once and refreshes in the background. Entries have a 24 h TTL, and expired entries still show offline. Pull to refresh forces a fetch. A persistent offline banner comes and goes with connectivity. Network-only actions (checkout, tips, review submit, address save) say they need a connection. A warm-cache cold start reaches an interactive Home in ≤ 2 s.
- **Errors:** never a raw error, stack trace, bare status code or server text. The app has distinct copy for no internet, backend unreachable, backend error and store purchase failed. Every error offers a retry or another way forward, shown inline rather than in modal dialogs.
- **Empty states:** seven states (guest basket, empty basket, guest orders, no orders, empty wishlist, no search results, no addresses), each with a mascot, a friendly line and an action. Predictable layouts load with skeletons, and the shimmer is off under Reduce Motion.
- **Layout:** product grids show 2 columns on phones and 4–5 on tablets. Tablets get listing | detail master–detail. Portrait and landscape work on phones and tablets with no lost content, and nothing sits behind notches, the dynamic island or system bars.
- **Accessibility:** every screen stays usable at 200% text with no clipping or overlap. Touch targets are ≥ 44 pt / 48 dp. Every element has a screen-reader label, and state is never shown by colour alone. All user-facing strings live in ARB files.

## Technical Decisions

- **Contract first:** filter, sort and search parameters and `GET /currencies` go into `backend/openapi/simian.yaml` before any implementation. The Dart client is regenerated, never hand-edited.
- **Search parameters:** `GET /products` takes `q`, `category`, `min_price_minor`/`max_price_minor` with `currency`, `min_rating` and `sort` (`price_asc`, `price_desc`, `rating`, `newest`). `GET /currencies` is public and returns integer `rate_ppm` and minor-unit digits.
- **Money:** amounts are `i64` EUR minor units on the wire (`*_eur_minor`). Conversion is per unit: `round_half_away_from_zero(eur_minor × rate_ppm / 1_000_000)`. A line is unit × quantity, and a total is the sum of converted lines.
  - Exactly one module per side converts: `domain::currency` in Rust and `core/currency` in Dart. Both pass the shared vectors in `backend/openapi/currency-vectors.json`, and a lint test on each side fails if any other module multiplies by a rate.
  - Price filters convert display bounds to EUR with the inverse rule, widened (floor the minimum, ceil the maximum), then re-filter on display price.
- **Catalogue:** each `*_translations` row has a generated `tsvector` column using its language's text-search config, with a GIN index. The English row is the per-field fallback. Lists use an opaque keyset cursor over (sort key, id), with `id` as the final tie-break. There is no offset pagination.
- **Mobile store:** one Drift database. The `catalogue` scope (categories, products, rates, config, device language and currency) keeps a TTL and survives sign-out. Repositories expose streams (emit cache, fetch, upsert), only repositories write Drift, and the UI reads providers.
- **Errors:** the API returns problem+json with a stable `code` enum (`unauthenticated`, `not_found`, `validation_failed`, `price_changed`, `card_declined`, `geocode_no_match`, `rate_limited`, `integrity_required`, `unavailable`, `internal`). One `core/errors` mapper turns a code, or a transport failure (`offline` or `unreachable`), into ARB copy. Unknown codes map to the generic retry message.
- **Adaptive UI:** widgets live in `core/ui/adaptive` and choose Cupertino or Material behaviour. Layout, offline, errors and empty states belong to `core/` (`core/store`, `core/connectivity`, `core/errors`, `core/ui/states`, `core/ui/adaptive`). A feature never imports another feature's data or UI.

## UX & Interaction Patterns

- **Breakpoints:**
  - Compact (< 600 dp): 2 columns (3 in landscape), bottom tab bar.
  - Medium (600–839 dp): 4 columns, bottom tab bar, listing + detail master–detail in landscape.
  - Expanded (≥ 840 dp): 5 columns, navigation rail, master–detail with listing 40% and detail 60%.
- **Spacing:** screen margins are 16 on phones and 24 on tablets, and grid gutters are 12.
- **Master–detail:** selecting a card replaces the detail pane without navigation. On compact widths every level is a pushed screen. On expanded widths, sheets become centred dialogs at most 560 dp wide. Landscape phones keep the phone layout with a reflowed grid, and sticky footers stay visible. Safe areas are respected, and bottom sheets pad for the home indicator.
- **200% text:** layouts reflow into a single column. Tab labels may wrap to two lines but never ellipsize. Titles wrap, and grid product titles truncate at 2 lines.
- **Search:** the Home search field opens a search screen with recent queries stored on the device only. Results use the listing pattern.
- **Filter and sort sheet:** opened from the listing toolbar ("Filter" with active count, "Sort: …"). It holds a category tree with the current category preselected, two price fields plus a slider in the active currency, rating chips (Any, 3★+, 4★+), "Show N results" and "Clear all". Active filters also appear as removable chips above the grid. Only one sheet is open at a time, and Android back closes the sheet first.
- **Language and currency:** set with native list pickers, and changes apply immediately.
- **Offline banner:** a slim strip under the app bar ("You're offline. Showing what we saved earlier."). It cannot be dismissed and never covers content.
- **Loading and empty states:** skeletons use `surface-sunken` blocks that match the final layout. Infinite scroll ends with "That's everything". Empty states show a mascot of at most 160 px (scaling down at large text), one display line and one primary button. Motion lasts 200–300 ms.

## Cross-Story Dependencies

- Story 3.1 depends on 1-3 (catalogue contract). Story 3.3 depends on 3.1, and story 3.2 depends on 3.1, 3.3 and 1-4.
- Story 3.4 depends on 3.2 and 1-6. Story 3.5 depends on 3.3 and 1-6. Stories 3.6, 3.7 and 3.8 depend only on 1-6 (mobile browse), which builds on the 1-7 theme tokens.
- Stories 3.6, 3.7 and 3.8 can proceed in parallel. They share `core/` and the catalogue UI, so keep their edits to their own `core/` areas.
- Later: Epic 4 adds signed-in preference carry-over (4-8) and the account-gated guest empty-state actions (4-5). Orders (Epic 6) reuse the master–detail pattern (order list | detail with map). Story 13-3 audits accessibility end to end.
