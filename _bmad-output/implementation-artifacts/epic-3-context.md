# Epic 3 Context: Shopping as a guest: search, currency, language, offline and polish

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A guest searches, filters and sorts the catalogue in their own language and currency, keeps browsing what they already saw when there is no signal, and never meets a raw error, a blank screen or a dead end. This epic turns the Epic 1 walking skeleton into a usable guest shopping experience: server-side full-text search and filtering, one shared currency rule on both sides, locale-driven preferences, an offline-first cache, consistent error/empty/loading states and adaptive tablet layouts.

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

**Search, filters, sort (FR-14, FR-15, FR-16, NFR-PF3)**
- A word in a product's title or description finds it (FR-14.AC-1); search combines with filters and sort (FR-14.AC-2); no matches shows the search empty state (FR-14.AC-3).
- Price range is entered in the active currency and every result's display price lies inside it (FR-15.AC-1); min rating means `rating_average ≥ r` (FR-15.AC-2); category includes descendants (FR-15.AC-3); one action clears all filters (FR-15.AC-4).
- Sorts `price_asc`, `price_desc`, `rating`, `newest` are correct across page boundaries with a stable tie-break (FR-16.AC-1).
- Search over 5,000 products: p95 ≤ 500 ms using database FTS only, no external search service (NFR-PF3).

**Language and currency (FR-29, FR-30, FR-31, NFR-M2, NFR-L1)**
- First launch uses the device language if supported, else English (FR-29.AC-1/AC-2); v1 ships English and Spanish, Spanish complete (FR-29.AC-5). Localised catalogue text falls back to English per field (FR-29.AC-4).
- Default currency by device region: ES → EUR, US → USD, unmapped → USD (FR-30.AC-1); v1 supports EUR, USD, GBP (FR-30.AC-4). Currency is independent of language. Guest overrides are stored on device (FR-29.AC-3, FR-30.AC-2) and apply immediately, repricing every visible price without restart.
- Prices stored once in EUR and converted at display time (FR-30.AC-3); rounded to the minor unit, no charm endings re-applied (FR-30.AC-5).
- Exactly one currency service per side; nothing else multiplies by a rate, proven by a lint/architecture test (FR-31.AC-1); phase-1 rates are hardcoded constants (FR-31.AC-2); a live source must be swappable without changing interface or callers (FR-31.AC-3, NFR-M2). Tip prices never go through it (FR-31.AC-4).
- No user-facing string outside ARB files; every locale falls back to English (NFR-L1).

**Offline cache and connectivity (FR-40, FR-41, NFR-PF2)**
- With a warm cache, catalogue screens show cached data immediately and update when the background refresh returns (FR-40.AC-1).
- Catalogue cache entries have a 24 h TTL [assumption]; expired entries are still shown when offline (FR-40.AC-2).
- Pull to refresh forces a fetch on catalogue (and later order) screens (FR-40.AC-3).
- User-scoped caches are cleared on sign-out and deletion (FR-40.AC-4) — owned by `UserSession` in later epics; the catalogue scope survives sign-out.
- Losing connectivity shows a persistent, unobtrusive offline banner that disappears when connectivity returns (FR-41.AC-1).
- Offline, cached catalogue, cached images, order history and the cart keep working; checkout and tips (and review submit, address save) show an inline "needs a connection" message instead of failing (FR-41.AC-2).
- A warm-cache cold start reaches an interactive Home in ≤ 2 s on a mid-range reference device (NFR-PF2).

**Errors, empty and loading states (FR-42, FR-43, NFR-R1)**
- Distinct messages for no internet, backend unreachable, backend error response and store purchase failed (FR-42.AC-1); every error offers retry or another way forward (FR-42.AC-2, NFR-R1); inline, not modal dialogs, except OS sheets (FR-42.AC-3); never a stack trace, bare status code or server text (FR-42.AC-4); skeletons instead of bare spinners where layout is predictable (FR-42.AC-6).
- The seven empty states (guest basket, empty basket, guest orders, no orders, empty wishlist, no search results, no addresses) each show mascot, localised copy and one action (FR-43.AC-1).

**Layout and accessibility (FR-45, NFR-A2)**
- Grids: 2 columns on phones, 4–5 on tablets (FR-45.AC-1); tablet master–detail for listing/detail (FR-45.AC-2); portrait and landscape with no lost content (FR-45.AC-3); nothing behind notches or system bars (FR-45.AC-4); every screen usable at 200% text (NFR-A2).

## Technical Decisions

- **Contract-first (AD-3, NFR-M1).** Change `backend/openapi/simian.yaml` first; regenerate the `dart-dio` client (never hand-edit); route-set test and response-schema validation in integration tests keep the server honest.
- **Money (AD-4).** Prices are `i64` EUR minor units (`*_eur_minor`) on the wire. Rates are integer `rate_ppm`, owned by `domain::currency` (Rust) and `core/currency` (Dart), served by public `GET /currencies`. Per-unit conversion: `round_half_away_from_zero(eur_minor × rate_ppm / 1_000_000)`; line = unit × qty; total = sum of lines. Both sides run `backend/openapi/currency-vectors.json`. Price filters convert display bounds to EUR with the widening inverse rule (floor min, ceil max), then re-filter on display price.
- **Catalogue queries (AD-10).** Per-language `*_translations` rows with a generated `tsvector` per language text-search config and GIN indexes; English row always exists as fallback. Keyset cursors only, opaque, encoding (sort key, id) with `id` as final tie-break; no offset pagination.
- **Offline-first store (AD-11).** One Drift database with two scopes: `catalogue` (categories, products, rates, config, hidden reviewers, device language and currency; has a TTL, survives sign-out) and `user` (cart, orders, addresses, wishlist, profile; wiped only by `UserSession`). Repositories expose streams that emit cache, then fetch, then upsert. Only repositories write Drift; UI reads Riverpod providers. Checkout, tips, review submit and address save are online-only and never queued. Images via `cached_network_image` with R2 paths joined to the configured CDN base URL.
- **Errors (AD-12).** API errors are `application/problem+json` `{type, title, status, code}`; `code` enum: `unauthenticated`, `not_found`, `validation_failed`, `price_changed`, `card_declined`, `geocode_no_match`, `rate_limited`, `integrity_required`, `unavailable`, `internal`. One `core/errors` mapper turns `code` plus transport failures `offline` / `unreachable` into ARB copy; unknown codes map to the generic retry message.
- **Mobile layout.** `features/<f>/{data,domain,ui}` over `core/` (`api`, `currency`, `store`, `errors`, `l10n`, `ui/adaptive`, connectivity); adaptive widgets in `core/ui/adaptive` choose Cupertino or Material; strings only in ARB.

## UX & Interaction Patterns

- **Five designed states per screen (UX-DR14):** skeleton loading (shimmer off under Reduce Motion), in-button action loading, cached/stale (cached content at once, quiet in-place refresh; "Last updated …" on offline order screens), empty (mascot + line + action), inline error panel (icon + message + "Try again", optional "Go to Home") with distinct copy for the four FR-42.AC-1 cases, offline banner, partial-failure fallbacks (broken image → fallback tile).
- **Offline banner:** slim, non-dismissible strip under the app bar, `offline-banner` / `on-offline-banner` colours (dark variants exist), cloud-off icon, never covers content. Copy: "You're offline. Showing what we saved earlier." Checkout offline: "Checkout needs a connection. Your basket is safe." Rate limited: "Whoa, that was fast! Give it a second and try again." [Retry] (UX-DR16).
- **Interaction primitives (UX-DR15):** pull to refresh on listings (and order screens); infinite scroll with a trailing skeleton row and "That's everything" at the end; no gesture-only actions; 200–300 ms motion.
- **Search and filters (UX-DR7):** Home search field opens a search screen with on-device recent queries; results reuse the listing pattern. Filter sheet: category tree (current preselected), two price fields + slider in active currency, rating chips (Any, 3★+, 4★+), "Show N results", "Clear all"; toolbar shows "Filter" with active count and "Sort: …"; active filters as removable chips above the grid. Only one bottom sheet at a time (UX-DR4).
- **Language and currency:** native list pickers in Profile settings (guests see them too, UX-DR2); changes apply immediately and reprice everything visible.
- **Breakpoints (UX-DR3):** compact < 600 dp (2 columns, 3 in landscape; bottom bar); medium 600–839 dp (4 columns; master–detail in landscape); expanded ≥ 840 dp (5 columns; navigation rail; master–detail 40/60). Respect safe areas.

## Cross-Story Dependencies

- 3.1 (contract) precedes 3.2 and 3.3; 3.2 also needs 3.3 (price-filter conversion) and Epic 1's catalogue API (1-4).
- 3.4 needs 3.2 and the Epic 1 mobile browse screens (1-6); 3.5 needs 3.3 and 1-6.
- 3.6, 3.7 and 3.8 depend only on 1-6. 3.6 owns `core/store` TTL/cache-then-network and `core/connectivity`; 3.7 owns the `core/errors` mapper and state widgets — 3.6's "needs a connection" and offline handling should be compatible with 3.7's `offline`/`unreachable` mapping.
- Later epics reuse these pieces: the user scope clearing and FR-40.AC-4 belong to `UserSession` (Epic 4); order screens' pull to refresh and "Last updated" (Epic 6); checkout/tip offline messages (Epics 5, 10). Rates in the `catalogue` scope come from 3.3's `GET /currencies`.
