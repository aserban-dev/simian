# Epic 5 Context: Basket and pretend checkout

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A signed-in user fills a local basket, picks a saved (geocoded) delivery address and a toy "play card", and places a pretend order that the server prices from the catalogue and stores exactly once. This completes the core loop of the app (guest to first pretend order) and produces the stored order record (snapshots, stage timestamps, coordinates) that order history, map tracking and delivery notifications in later epics are built on.

## Stories

- Story 5.1: Orders and addresses contract
- Story 5.2: Local basket
- Story 5.3: Addresses API with geocoding
- Story 5.4: Mobile addresses
- Story 5.5: Order creation API
- Story 5.6: Mobile checkout and confirmation

## Requirements & Constraints

- **Basket:** add, remove and change quantity; adding an existing product increments; quantity per line 1–10. Local only, works offline, survives restart, never synced; cleared on sign-out and on a successful order. Subtotal in the active currency updates at once. Adding to basket is an account-gated action.
- **Checkout:** shows lines, total, default address preselected (or "Add address") and the play cards. Cannot confirm without an address and a card. Offline, checkout can't open or confirm and is never queued. A double tap or retry after timeout creates at most one order. Every checkout surface states the payment is pretend.
- **Server pricing:** the backend prices from current catalogue prices, never client prices. The client sends the total it displayed; on mismatch nothing is created and the response carries new lines and total, so the stored total is always the one the user confirmed.
- **Play cards:** a small hardcoded set; no card number/expiry/CVC field anywhere. One card always declines (no order, friendly inline message). Only a play-card id is stored.
- **Confirmation:** order number, estimated delivery window (from `out_for_delivery_at` to `delivered_at`, device time zone) and "No real money moved".
- **Order record:** user, created time, currency the user saw and total in it, address text and destination coordinates (snapshot from the address's stored geocode), origin warehouse (fictional fixed list, chosen deterministically from the order id), four stage timestamps, and lines with product, quantity, unit price, title and image snapshots. Later product changes or address deletion never alter an order.
- **Stage timestamps:** all four set in the `POST /orders` transaction, never changed; `created_at ≤ processing_at < shipped_at < out_for_delivery_at < delivered_at`; delivered 2–5 days after creation. No job or cron drives stage progression.
- **Addresses:** add/edit/delete; exactly one default whenever any exist. Geocode once on create/edit and store lat/lng; listing or ordering never geocodes. No match: not saved, inline message with retry.
- **Security:** every user-scoped query filters by the caller's user id; not-owned resources (orders, addresses) return 404. `POST /orders` has a tighter per-user rate limit (10/min) than other authenticated routes (120/min, burst 30); 429 `rate_limited` with `Retry-After`.

## Technical Decisions

- **Contract first.** `backend/openapi/simian.yaml` (hand-written OpenAPI 3.0.3) is the single source and changes before any server or client code. The Dart `dart-dio` client in `mobile/packages/simian_api/` is regenerated from it with the pinned generator and never hand-edited. Server is checked, not generated: a route test asserts YAML path/method set equals the axum router; integration tests validate every response body against the YAML schemas. Endpoints contracted before their implementation use the `x-simian-pending: <story-key>` marker. JSON fields `snake_case`; ids are UUID v7 strings; times RFC 3339 UTC with `Z`; absent values are `null`, never `0`/`""`/`-1`.
- **Addresses API:** `GET/POST /me/addresses`, `PATCH/DELETE /me/addresses/{id}`. Geocode-no-match is 422 `geocode_no_match` and saves nothing; a switched-off, blocked or throttled geocoder (through the shared outbound client, system `geocoding`) returns 503 `unavailable`. One owning store module per table (`addresses`, `orders`).
- **Orders API:** `POST /orders`, `GET /orders` (opaque keyset cursor, newest first, no offset paging), `GET /orders/{id}` returning origin, destination, the four timestamps, delivery window data and line snapshots.
- **Idempotency:** `POST /orders` requires an `Idempotency-Key` UUID header; `UNIQUE(user_id, idempotency_key)`. First success 201; a replay with the same key returns the original order with 200. Body: `currency`, `displayed_total_minor` (in that currency), `play_card_id`, `address_id`, lines.
- **Pricing and money:** prices are `i64` EUR minor units on the wire (`*_eur_minor`); rates are integer ppm. Conversion is per unit, `round_half_away_from_zero(eur_minor × rate_ppm / 1_000_000)`, line = converted unit × quantity, total = sum of converted lines. Only `domain::currency` (Rust) and `core/currency` (Dart) convert; both run the shared `backend/openapi/currency-vectors.json`, and a lint test fails if any other module multiplies by a rate. If the server total in `currency` ≠ `displayed_total_minor`: 409 `price_changed` with the current lines and total, nothing created. Play card `decline`: 402 `card_declined`, nothing created. Persist `currency`, `rate_ppm`, each line's `unit_price_eur_minor` and `unit_price_display_minor`, and `total_display_minor`; order screens show stored amounts, never re-convert.
- **Errors (problem+json, RFC 9457):** `{type, title, status, code}` with `code` an enum in the contract: `unauthenticated`, `integrity_required`, `not_found`, `validation_failed` (with a `fields` map of field → reason code), `price_changed`, `card_declined`, `geocode_no_match`, `rate_limited`, `unavailable`, `internal`. Never a 200 with an error body. The client maps code + transport state (`offline`, `unreachable`) to ARB strings in one `core/errors` mapper; unknown codes fall back to the generic retry message.
- **Derived stage:** stage and parcel position are never stored. `domain::delivery::plan(order_id, created_at)` deterministically returns the four timestamps and the origin warehouse. Stage/position are pure device functions in `mobile/lib/core/delivery/` (epic 6).
- **One transaction:** order, items, stage timestamps and three `push_stage` jobs (at `shipped_at`, `out_for_delivery_at`, `delivered_at`) are written together; jobs never change order data.
- **Auth headers:** `Authorization: Bearer <Firebase ID token>` and `X-Firebase-AppCheck` on these non-public routes (401 `integrity_required` when enforced and missing).
- **Order numbers:** `SIM-` + 8 Crockford base32 chars derived from the order id.
- **Mobile store:** basket, orders and addresses live in the `user` Drift scope (wiped only by `UserSession`). Checkout and address save are online-only and never queued. Only repositories write Drift; strings only in ARB (en/es).
- **Logging:** only C-9 allowlisted fields; never user ids, addresses, tokens or bodies.

## UX & Interaction Patterns

- Product detail sticky footer "Add to basket" + snackbar "Added to basket" / "View basket"; at 10 the button reads "Max 10 in basket" and is disabled. Light haptic on add and on play-card select; success haptic on order placed.
- Quantity stepper (48 dp) becomes a trash "Remove" at 1; subtotal change is announced. Swipe-to-delete on basket and address rows always has a visible button equivalent.
- Single scrolling checkout: Items (collapsible), Deliver to (default address card + "Change" opening an address picker sheet with "Add address"), Play card carousel of 4 cards with Rotten Banana last, Total. Sticky footer: Pretend badge, total, "Place pretend order" (never "Pay"); disabled hints "Choose a delivery address" / "Choose a play card"; in-button spinner, repeat taps ignored. Play cards look like toys and share no visual element with the tip sheet; the declining card is marked by more than colour.
- Copy: "Pretend payment — no real money moves."; declined: "Rotten Banana was declined (it always is). Pick another play card."; price changed: "Some prices changed since you added them. Check the new total and place your order again."; offline: "Checkout needs a connection. Your basket is safe."; confirmation shows number, window and "No real money moved".
- Address form: name, street, city, postcode, country picker, "Make default" switch; no-match message under street: "We couldn't find this address on the map. Check it and try again." Deleting the default makes the next one default; empty state when none.
- At 200% text the checkout footer stacks. At most one bottom sheet at a time.

## Cross-Story Dependencies

- 5.1 (contract) depends on 4-1 (identity contract) and gates 5.3 and 5.5.
- 5.2 depends on 4-5 (account sheet / gated actions) and 3-3 (currency service).
- 5.3 depends on 5.1, 4-2 (`AuthUser` extractor) and 2-4 (system blocks/holds); it contacts `maps.googleapis.com`, so it stays blocked until that source-register row is `Approved`.
- 5.4 depends on 5.3 and 3-7 (error mapping, empty states).
- 5.5 depends on 5.1, 5.3, 3-3 and 2-5 (job runner, for `push_stage` jobs).
- 5.6 depends on 5.5, 5.2 and 5.4.
- Epic 6 (order list/detail, map tracking) and epic 7 (stage notifications) consume the order shape and timestamps defined here.
