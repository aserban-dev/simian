---
title: "PRD: Simian"
status: final
created: 2026-12-05
updated: 2026-12-05
author: Onofrei (PM)
sources:
  - _bmad-output/planning-artifacts/briefs/brief-simian-2026-12-05/brief.md
  - _bmad-output/planning-artifacts/briefs/brief-simian-2026-12-05/addendum.md
  - docs/initial-spec.md (v0.5, approved 2026-12-05)
run: 20261205-190841-full (stage requirements, step prd, round 2)
---

# PRD: Simian

## 1. Summary

Simian is a mobile shopping playground for iOS and Android. People browse a large catalogue of cheap, brand-free goods, fill a basket, "pay" with a toy play card and watch a pretend parcel travel across a map to their address. No money moves for purchases, no card data is ever entered, and nothing ships. The one real payment is an optional tip to the developer ($3, $5 or $10) through the App Store or Google Play, kept visibly separate from the pretend checkout.

Simian is a complete entertainment app, published on both stores. It is never presented as a demo (App Store guideline 2.2). For the owner it is also a production-grade reference product: guest browsing, social sign-in, catalogue and search, cart, checkout, order tracking, push, in-app purchase, accessibility, localisation, and infrastructure as code.

Spec section references (§n) point to `docs/initial-spec.md` v0.5, which stays the source of detail. Tech choices live in `addendum.md`.

## 2. Goals and success metrics

### 2.1 Goals

- **G-1** A realistic, polished end-to-end shopping experience (browse → basket → checkout → tracked delivery) that is fun with no financial risk.
- **G-2** A complete, store-approved mobile product on both platforms, exercising the full stack listed in §1.1.
- **G-3** No payment-data regulatory scope: Simian never handles a payment instrument (no PCI-DSS, no payment-data GDPR duties).
- **G-4** An honest product: no dark patterns, no fake urgency, and no way to confuse pretend and real money.

### 2.2 Success metrics

v1 ships without analytics or crash reporting (out of scope, §25), so every metric below is measurable from store consoles, tests or the backend database. [ASSUMPTION] The spec sets no numeric targets; these are derived from its requirements.

| ID | Metric | Target | Measured by |
|---|---|---|---|
| SM-1 | Store approval | Approved on both stores with no rejection under guidelines 2.2, 3.1.1 or 4.8; tip products approved with the first app version | App Store Connect, Play Console |
| SM-2 | Core loop works end to end | The journey UJ-1 passes as an automated end-to-end test on both platforms, with no dead end | E2E suite |
| SM-3 | Catalogue integrity | 100% of products have ≥1 image returning HTTP 200; 0 real brand names; two seed runs produce byte-identical catalogue data | Seed verify step (FR-61.AC-4), determinism test (FR-58.AC-5) |
| SM-4 | Tip correctness | All tip cases in FR-49 and FR-50 pass in sandbox; 0 automatic Google refunds for unconsumed purchases | QA sandbox runs, Play Console |
| SM-5 | Account deletion | Deleting an account leaves 0 rows tied to that user apart from the FR-10.AC-9 deletion marker, which is gone after its expiry; a token for the deleted UID creates no row | Integration test |
| SM-6 | Accessibility | Every palette text/background pair meets WCAG AA; every screen usable at 200% text | Automated contrast check, manual audit |
| SM-7 | Hobby-scale cost | 1 API replica; Firebase, Maps SDK and R2 within free tiers at launch traffic | Azure and provider billing |
| SM-8 | Store rating | [ASSUMPTION] Average ≥ 4.0 on both stores after 50 ratings | Store consoles |

### 2.3 Counter-metrics

Watch these so the metrics above are not met at the cost of trust:

- **CM-1 Money confusion.** Store reviews or support mails saying the user thought they were charged for a purchase, or did not know a tip was real. Target: none. Any case is treated as a defect in copy or styling.
- **CM-2 Tip pressure.** Tip refund requests and reviews calling the tip sheet pushy. A rising count means the post-order sheet is too insistent, even if tip revenue rises.
- **CM-3 Sign-up friction.** Store reviews complaining about being forced to sign in. The account prompt must appear only for the actions in FR-2.

## 3. Users and journeys

[ASSUMPTION] The spec has no user research or personas. The audiences below come from the brief and are hypotheses to confirm after launch.

- **Recreational browser** — adults who enjoy browsing deals and filling baskets but want to spend less.
- **Families and teens** — target audience 13+ for store declarations (NFR-P7); the content rating is expected to be 4+ / Everyone, which describes content, not audience. Real money is possible only through a tip in the native store sheet, which platform parental controls already gate.
- **Supporter** — any user, guest or signed in, who wants to give $3–$10.
- **Owner/operator** — runs the seed tool, Terraform plans and Ansible playbooks; approves external systems.

### UJ-1 Guest to first pretend order

Ana opens Simian for the first time on the bus. Nothing asks her to sign in. She taps the Home category, scrolls socks and slippers, searches "lamp", filters to 4 stars and up, and opens a product. She taps "Add to basket"; a bottom sheet says "Create a free account to fill your basket" and offers Apple, Google and Facebook. She signs in with Apple, and the lamp lands in her basket on the same screen. At checkout she adds her address, picks a toy play card and confirms. The confirmation shows her order number, a delivery window and "No real money moved". A tip sheet offers the three tips at the prices her store shows, with a clear "Not now"; she closes it. The app then asks whether she wants delivery notifications.

### UJ-2 Watching the parcel

Two days later Ana gets a "Your parcel is out for delivery" notification. Tapping it opens the order detail, where a marker moves along a line from the warehouse to her street. On a flight with no signal she reopens the order: the last known state and map are still there.

### UJ-3 Tipping as a guest

Radu never makes an account. He likes the app and opens Settings → "Support Simian". The sheet shows the three tips in his store currency ("€3,49") and states that this is a real, optional payment that unlocks nothing. He picks one, the native store sheet appears, he confirms, and the mascot thanks him.

### UJ-4 Leaving

Ana deletes her account from Profile. After confirming, all her data is erased, the app returns to guest mode, and the catalogue is still there.

## 4. Scope

### 4.1 In v1

Guest browsing; social sign-in with lazy account creation; catalogue, search, filters, sort; product detail and reviews; cart; pretend checkout with play cards; orders and simulated delivery with a map; delivery push notifications; profile with addresses, wishlist and notification preferences; account deletion; language and currency overrides with fixed rates; offline caching; phone and tablet layouts; accessibility; photo credits; tips through StoreKit 2 and Play Billing; app integrity once per session with per-user and edge rate limits; the seed CLI and image pipeline; Terraform for Azure; Ansible day-2 playbooks; branding and store listings.

### 4.2 Out of scope (explicit)

From spec §1.2 and §25 (future work), plus PM decisions marked [ASSUMPTION]:

- Real payment processing for products; real fulfilment or logistics.
- User-entered card data of any kind.
- Any tip path other than store in-app purchase; external donation links (PayPal, Ko-fi, Stripe).
- Server-side tip receipt validation and a "supporters" count.
- Admin web interface (§16.2).
- Live exchange rates (phase 2; the seam is in FR-31).
- Road-following delivery routes (Directions API).
- Signed CDN URLs or hotlink protection.
- Server-side cart sync across devices.
- Analytics and crash reporting (Crashlytics).
- Generated product images (OD-4 default: no).
- DPoP-bound tokens (v2).
- Pexels as an image source unless the owner decides OD-3 for it.
- [ASSUMPTION] Promotional push messages. The spec calls them optional; v1 sends delivery notifications only, which keeps the "no fake urgency" rule simple.
- [ASSUMPTION] Email/password or phone sign-in. Only the three social providers are offered.

## 5. Functional requirements

Each FR has acceptance criteria `FR-n.AC-m`. "Guest" means no signed-in account; "user" means signed in.

### 5.1 Access, accounts and authentication (§3)

**FR-1 Guest access.** Anyone can use Simian without an account.
- FR-1.AC-1: Given a fresh install, when the app launches, then the home screen opens and no sign-in prompt or screen is shown.
- FR-1.AC-2: Given a guest, they can browse categories, search, filter, sort, open product detail, read reviews, change language and currency, open the tip sheet, and read photo credits, privacy policy and About, without any account prompt.
- FR-1.AC-3: Given a guest, the basket and orders tabs are visible and open the guest empty states in FR-43 and FR-44.

**FR-2 Account-gated actions.** These actions need an account: add to basket, open checkout or place an order, save to wishlist, write a review, add a delivery address, turn on delivery notifications.
- FR-2.AC-1: Given a guest, when they trigger any action in the list, then the account prompt (FR-3) opens and the action does not run.
- FR-2.AC-2: Given a guest, no action outside the list opens the account prompt.
- FR-2.AC-3: Given a request from a client without a valid token to any non-public endpoint (FR-8), then the API returns 401 and changes nothing.

**FR-3 Account prompt.** A dismissible bottom sheet explains in one line why an account is needed and offers the providers.
- FR-3.AC-1: The sheet shows a one-line reason specific to the triggering action (for example "Create a free account to fill your basket").
- FR-3.AC-2: The sheet lists every provider available on the platform (FR-4); sign-up and sign-in are the same step and the sheet says so for returning users.
- FR-3.AC-3: When the guest dismisses the sheet, it closes, the guest stays on the same screen and nothing else changes.

**FR-4 Sign-in providers.** Google and Facebook on both platforms; Sign in with Apple on iOS only.
- FR-4.AC-1: On iOS the sheet offers Sign in with Apple, Google and Facebook (guideline 4.8).
- FR-4.AC-2: On Android the sheet offers Google and Facebook only; Sign in with Apple is iOS-only (owner decision, 2026-12-05). Firebase issues the ID token for every provider (FR-8).
- FR-4.AC-3: When a provider fails or the user cancels it, the sheet stays open with an inline message (cancel: no message) and the user can retry or pick another provider.
- FR-4.AC-4: Each provider is an external system (§8); a provider is shipped only after its `docs/source-register.md` row is `Approved` (OD-6). On iOS, Google or Facebook ship only together with Sign in with Apple (guideline 4.8).
- FR-4.AC-5: Each provider can be switched off by configuration without an app release; a disabled provider disappears from the sheet and existing users of the other providers are unaffected (S-8).

**FR-5 Lazy account creation.** The first successful sign-in creates the account; there is no registration form.
- FR-5.AC-1: Given a Firebase UID with no user row and no deletion marker (FR-10.AC-9), when the first authenticated API call arrives, then the backend creates exactly one user row keyed by that UID and serves the call. A UID with a deletion marker is never re-provisioned (FR-10.AC-9).
- FR-5.AC-2: Given two concurrent first calls for the same UID, then only one user row exists afterwards.
- FR-5.AC-3: The user row stores only the data allowed in NFR-P1.

**FR-6 Resume the started action.** After sign-in the app completes the action that opened the prompt and returns to the same screen.
- FR-6.AC-1: Given a guest who tapped "Add to basket" on product P, when sign-in succeeds, then P is in the basket with quantity 1 and the product screen for P is shown.
- FR-6.AC-2: The same holds for each gated action in FR-2 (wishlist save, review composer opens, address form opens, checkout opens, notification opt-in proceeds).

**FR-7 Carry device preferences.** On account creation, the guest's language and currency choices are copied to the new profile.
- FR-7.AC-1: Given a guest who set language Spanish and currency GBP, when their account is created, then `GET /me` returns language Spanish and currency GBP.
- FR-7.AC-2: Given a returning user signing in on a new device, their profile preferences win over the device's guest preferences. [ASSUMPTION]

**FR-8 Token validation.** The API trusts only valid Firebase ID tokens and never issues its own session tokens.
- FR-8.AC-1: A request with a valid token (RS256 signature against Google's published Firebase keys, issuer `https://securetoken.google.com/<project-id>`, audience `<project-id>`, unexpired, issued-at not in the future) and whose UID has no deletion marker (FR-10.AC-9) is accepted and resolved to the Firebase UID. The deletion-marker check is part of token validation and runs before any user lookup or provisioning (FR-5.AC-1).
- FR-8.AC-2: A request with a bad signature, wrong issuer, wrong audience, expired token or future issued-at returns 401, and so does a request whose token is otherwise valid but whose UID has a deletion marker (FR-10.AC-9); no row is created and nothing is stored for it.
- FR-8.AC-3: Signing keys are cached and refreshed according to the keys endpoint's cache headers; a key rotation does not cause 401s for valid tokens.
- FR-8.AC-4: Public endpoints (§15: categories, products, product detail, reviews list, credits) respond without a token.
- FR-8.AC-5: Tokens never appear in logs (NFR-S3).

**FR-9 Sign out.** Signing out returns the app to guest mode.
- FR-9.AC-1: After sign-out, the basket, orders, addresses and wishlist caches are empty on the device and the guest empty states show.
- FR-9.AC-2: After sign-out, the catalogue cache is still present and browsable offline.
- FR-9.AC-3: After sign-out, the device's push token is unregistered from that user so it gets no further delivery notifications. [ASSUMPTION]

**FR-10 Account deletion.** A user deletes their account and all their data from inside the app; the same request is available at a web URL listed in both stores.
- FR-10.AC-1: Profile offers "Delete account" with one confirmation step that states what will be erased and that it cannot be undone.
- FR-10.AC-2: When confirmed, the backend deletes the user's profile, addresses, orders and order items, wishlist, reviews, device tokens and preferences; afterwards no row references the user except the FR-10.AC-9 deletion marker, which holds no personal data and expires (SM-5). The `rating_average` and `rating_count` of every product the user reviewed are recomputed in the same transaction (as FR-17.AC-2).
- FR-10.AC-3: The user's Firebase Authentication account is deleted as well.
- FR-10.AC-4: After deletion the app is in guest mode with user caches cleared (as FR-9).
- FR-10.AC-5: A public web page explains how to request deletion; its URL is entered in both store listings. [ASSUMPTION] The page explains the in-app path and gives a contact address; it is not a self-service web app.
- FR-10.AC-6: Meta's data-deletion requirement for Facebook Login is met: the Facebook app settings carry a "User data deletion" instructions URL pointing to the FR-10.AC-5 page, and that page explains how a user who signed in with Facebook gets all their Simian data deleted (in-app path or contact address) and that removing Simian in their Facebook settings does not by itself delete it. [ASSUMPTION] Instructions URL, not a data-deletion callback endpoint; the stage-4 ADR may choose the callback instead.
- FR-10.AC-7: For a user who signed in with Apple (iOS), deletion revokes Sign in with Apple on the device (App Store guideline 5.1.1(v)): at the confirmation the app re-authenticates with Apple and passes the fresh authorization code to Firebase (`revokeTokenWithAuthorizationCode`), up to 3 attempts. A failed revocation does not stop the deletion of Simian data. The backend never receives or stores an Apple token or code.
- FR-10.AC-8: Deletion requests made through the FR-10.AC-5 contact address are completed within 30 days. [ASSUMPTION]
- FR-10.AC-9: Given an account deleted through FR-10.AC-2, when any request arrives with a token for the deleted UID that passes FR-8.AC-1 (for example an unexpired token on a second signed-in device), then the API returns 401, creates no row and stores no data. This is achieved with a deletion marker written in the same transaction as FR-10.AC-2: a keyed hash (HMAC-SHA-256 with a server-side secret) of the UID plus the deletion time, nothing else. Token validation checks the marker before FR-5.AC-1 runs. The marker is kept until the Firebase Authentication deletion (FR-10.AC-3) has succeeded plus the maximum Firebase ID token lifetime (1 hour), then removed automatically.
- FR-10.AC-10: Given the Firebase Authentication deletion (FR-10.AC-3) fails, then the Simian data is still deleted, the deletion marker stays (so tokens minted later for that UID are refused too), the Firebase deletion is retried with backoff until it succeeds, and a failure that persists beyond 24 hours raises an alert to the owner (logged without the UID in clear text, NFR-S3). While the retry is pending, every request with a token for that UID gets 401 and creates no row (FR-10.AC-9).
- FR-10.AC-11: Integration tests cover: (a) delete on device A, then a request from device B with a still-unexpired token for the same UID returns 401 and the user table has no row for that UID; (b) the same while the Firebase deletion is failing and being retried; (c) after the marker expires, no row references the user (SM-5).

### 5.2 Catalogue and browsing (§4)

**FR-11 Category browsing.** Home shows a category grid with drill-down into subcategories.
- FR-11.AC-1: Home shows the 8 top-level categories in `sort_order`, each with name (localised) and image.
- FR-11.AC-2: Tapping a category with children shows its subcategories; tapping a leaf shows its product listing.

**FR-12 Product listing.** A paginated, infinitely scrolling grid.
- FR-12.AC-1: Scrolling to the end of a page loads the next page with no duplicates or gaps until the last product.
- FR-12.AC-2: Each card shows primary image, title, display price (FR-30) and, if discounted, the struck-through original price and the discount; plus rating average.
- FR-12.AC-3: A loading page shows skeleton cards (FR-42.AC-6).

**FR-13 Product detail.** Image carousel, title, price, description, rating summary and review list.
- FR-13.AC-1: The detail screen shows all images in `sort_order` in a swipeable carousel, the primary image first.
- FR-13.AC-2: It shows localised title and description, price with discount as in FR-12.AC-2, rating average and count, and the first page of reviews with a way to load more.
- FR-13.AC-3: It offers "Add to basket" and "Save to wishlist" (both gated, FR-2).

**FR-14 Search.** Full-text search across title and description.
- FR-14.AC-1: Given a query word that appears in a product's title or description, that product is in the results.
- FR-14.AC-2: Search combines with filters and sort (FR-15, FR-16).
- FR-14.AC-3: No matches show the search empty state (FR-43).

**FR-15 Filters.** Category, price range and minimum rating.
- FR-15.AC-1: With a price range set in the active currency, every result's display price lies inside it.
- FR-15.AC-2: With minimum rating r, every result has `rating_average ≥ r`.
- FR-15.AC-3: With a category filter, every result is in that category or its descendants.
- FR-15.AC-4: Filters can be cleared in one action.

**FR-16 Sorting.** Price ascending, price descending, rating, newest.
- FR-16.AC-1: Each sort order returns results correctly ordered across page boundaries, with a stable tie-break.

**FR-17 Reviews.** Anyone reads reviews; users write them; abusive reviews can be reported and removed.
- FR-17.AC-1: `GET /products/{id}/reviews` is public and paginated, newest first. Each review shows the reviewer as first name plus last initial (for example "Ana P."), derived from the provider display name, or "Simian shopper" when none; email, avatar and full name are never public (NFR-P1, NFR-P4).
- FR-17.AC-2: A user submits a rating 1–5 and a comment; afterwards the review appears on the product and the product's rating average and count include it.
- FR-17.AC-3: A rating outside 1–5 or an over-long comment is rejected with a clear inline message. [ASSUMPTION] Comment limit 1,000 characters.
- FR-17.AC-4: [ASSUMPTION] A user may have at most one review per product; submitting again edits it.
- FR-17.AC-5: Any user can report a review; a reported review stays visible until removed. The owner removes it with a command of the seed/admin CLI, after which it no longer appears and no longer counts in the rating. [ASSUMPTION] No admin UI exists in v1.
- FR-17.AC-6: Seeded reviews show a generated reviewer name and are indistinguishable in layout from user reviews.
- FR-17.AC-7: A submitted comment is checked against a maintained objectionable-words list (per supported language); a match is rejected with an inline message and nothing is stored. [ASSUMPTION] The list lives with the backend.
- FR-17.AC-8: The owner lists reported reviews (newest report first, with report count) with a CLI command, and can block a user from writing reviews; a blocked user's reviews are hidden and stop counting in ratings.
- FR-17.AC-9: Any user can hide all reviews by a given reviewer on their own device ("Hide reviews from this person"); the choice persists on that device.
- FR-17.AC-10: A support contact address is published in About, on the privacy policy page and in both store listings (App Store guideline 1.2).

### 5.3 Images (§5)

**FR-18 CDN delivery.** Images are fetched by the app directly from public R2 URLs.
- FR-18.AC-1: No API response contains image bytes; product and category payloads carry image URLs or paths only.
- FR-18.AC-2: Each image is available as a thumbnail (300 px) and a detail (1200 px) WebP variant; lists use thumbnails, the carousel uses detail.

**FR-19 Client image handling.** Disk cache, placeholder and error fallback.
- FR-19.AC-1: A previously viewed image loads with no network.
- FR-19.AC-2: While an image loads it shows a placeholder; if it fails it shows an error fallback, and the rest of the grid renders normally.
- FR-19.AC-3: Every image has a semantic label from `alt_text` (NFR-A3).

### 5.4 Cart and pretend checkout (§6)

**FR-20 Cart.** Users add, remove and change quantity; the cart is stored locally and is authoritative on the device.
- FR-20.AC-1: Adding a product already in the cart increases its quantity; setting quantity to 0 or tapping remove takes it out.
- FR-20.AC-2: The subtotal shows in the active currency and updates at once on every change.
- FR-20.AC-3: All cart operations work offline and survive an app restart.
- FR-20.AC-4: [ASSUMPTION] Quantity per line is limited to 1–10.
- FR-20.AC-5: The cart is not synced to the server in v1 (out of scope); it is cleared on sign-out and on a successful order.

**FR-21 Checkout flow.** Review basket → select or add delivery address → select play card → confirm.
- FR-21.AC-1: Checkout shows the basket lines and total, the default address preselected (or "Add address" if none), and the play cards.
- FR-21.AC-2: The user cannot confirm without an address and a play card selected.
- FR-21.AC-3: On confirm with a non-declining card, the backend creates one order (FR-24) and the confirmation (FR-23) shows.
- FR-21.AC-4: Offline, checkout cannot be opened or confirmed and the app says checkout needs a connection; it is never queued.
- FR-21.AC-5: A double tap or retry after a timeout creates at most one order. [ASSUMPTION] The client sends an idempotency key with `POST /orders`.
- FR-21.AC-6: Every checkout screen shows that the payment is pretend and no real money moves.
- FR-21.AC-7: The backend prices the order from current catalogue prices, not prices sent by the client.
- FR-21.AC-8: The client sends the total it displayed; if the backend's total differs, no order is created and the response carries the new prices and total; the app updates the basket lines and asks the user to confirm again. The stored total (FR-24.AC-3) is therefore always the total the user confirmed.

**FR-22 Play cards.** A small fixed set of cosmetic, toy-styled cards; no card data is ever entered or stored.
- FR-22.AC-1: The app offers only hardcoded play cards (for example `4242 4242 4242 4242`); there is no field anywhere to type a card number, expiry or CVC.
- FR-22.AC-2: One play card always declines: confirming with it creates no order and shows a friendly inline "declined" message with the option to pick another card.
- FR-22.AC-3: Play cards are visually styled as toys and labelled as pretend; their style shares no visual element with the tip sheet (reviewed by Safta (UX Designer) against FR-48).
- FR-22.AC-4: Nothing about the selected play card is stored with the order beyond a play-card identifier. [ASSUMPTION]

**FR-23 Order confirmation.** Shows order number, estimated delivery window and "No real money moved".
- FR-23.AC-1: After a successful order, the confirmation shows the order number, the estimated delivery window (from FR-25 timestamps) and the line "No real money moved".
- FR-23.AC-2: The tip sheet (FR-46.AC-1) appears over the confirmation only after it is shown, and closing it leaves the confirmation in place.

### 5.5 Orders and delivery tracking (§7)

**FR-24 Order record.** An order stores user, created time, total, currency, delivery address, origin and destination coordinates, the four stage timestamps, and line items with snapshots.
- FR-24.AC-1: Each order line stores product, quantity, unit price at purchase, title snapshot and image snapshot.
- FR-24.AC-2: Given an order, when the product's title, price or images later change or the product is removed, then the order detail still shows the original title, price and image.
- FR-24.AC-3: The order stores the currency the user saw and the total in that currency. [ASSUMPTION] Total = sum of converted line prices at order time.
- FR-24.AC-4: The order stores the destination coordinates from the address's stored geocode (FR-33) and an origin warehouse assigned at checkout.
- FR-24.AC-5: [ASSUMPTION] The origin is chosen from a fixed list of fictional warehouse locations, deterministically from the order id.

**FR-25 Stage timestamps up front.** At order creation the backend sets `processing_at`, `shipped_at`, `out_for_delivery_at` and `delivered_at`.
- FR-25.AC-1: All four timestamps are set in the `POST /orders` transaction and never change afterwards.
- FR-25.AC-2: `created_at ≤ processing_at < shipped_at < out_for_delivery_at < delivered_at`.
- FR-25.AC-3: [ASSUMPTION] `delivered_at − created_at` is between 2 and 5 days, so a parcel visibly moves within a normal week of use. The exact spread is a backend constant.
- FR-25.AC-4: No background job, cron or courier feed is involved in stage progression.

**FR-26 Current stage on the device.** The client derives the stage by comparing now with the stored timestamps.
- FR-26.AC-1: Given now between `shipped_at` and `out_for_delivery_at`, the order shows "Shipped"; the same rule applies at every boundary: before `processing_at` the stage is "Order placed", then "Processing", "Shipped", "Out for delivery", and "Delivered" at or after `delivered_at`.
- FR-26.AC-4: The "delivery window" shown in FR-23.AC-1 and FR-27 is the date range from `out_for_delivery_at` to `delivered_at`, in the device's time zone (for example "Tue 8 – Wed 9 Dec").
- FR-26.AC-2: The derivation is a pure function of (timestamps, now), unit-tested at each boundary.
- FR-26.AC-3: An open order detail screen updates its stage when a boundary passes, without a refresh.

**FR-27 Map tracking.** The order detail shows a map with the route line and a parcel marker moving along a straight line.
- FR-27.AC-1: `GET /orders/{id}` returns origin, destination and the delivery window.
- FR-27.AC-2: The marker's position is the straight-line interpolation between origin and destination by the elapsed fraction of the window between `shipped_at` and `delivered_at` [ASSUMPTION: before `shipped_at` the marker sits at the origin], clamped to [0, 1].
- FR-27.AC-3: The map draws the origin–destination polyline and animates the marker; all motion is computed on the device and the server holds no parcel position.
- FR-27.AC-4: If the map cannot load (offline, SDK error), the order detail still shows stage and window as text, with a retry for the map.

**FR-28 Order history.** A list of past orders, newest first, with detail.
- FR-28.AC-1: The orders tab lists the user's orders newest first with number, date, total and current stage.
- FR-28.AC-2: Order detail shows line items, totals, address, current stage and map.
- FR-28.AC-3: The last fetched list and details are viewable offline, marked as last known state.
- FR-28.AC-4: A user can never read another user's order: `GET /orders/{id}` for an order they do not own returns 404.

### 5.6 Localisation, currency and language (§8)

**FR-29 Language.** Detected from the device locale, falls back to English, overridable.
- FR-29.AC-1: With the device locale set to a supported language, the app shows that language on first launch.
- FR-29.AC-2: With an unsupported locale, the app shows English.
- FR-29.AC-3: A guest's language override is stored on the device; a user's is stored on the profile (`PATCH /me`) and applied on their other devices at sign-in.
- FR-29.AC-4: Category names, product titles and descriptions come back localised for the chosen language, with English as fallback per field.
- FR-29.AC-5: [ASSUMPTION] v1 ships English and Spanish.

**FR-30 Currency.** Default from the device locale, overridable; prices stored once in a base currency and converted for display.
- FR-30.AC-1: With device region Spain the default currency is EUR; with US it is USD; with an unmapped region it is [ASSUMPTION] USD.
- FR-30.AC-2: A guest's currency override is stored on the device; a user's on the profile. Currency is independent of language.
- FR-30.AC-3: The database stores each price once in the base currency [ASSUMPTION: EUR, matching the §17.3 price bands]; every displayed price, filter bound and subtotal is converted at display time through FR-31.
- FR-30.AC-4: [ASSUMPTION] v1 supports EUR, USD and GBP.
- FR-30.AC-5: Converted prices are rounded to the currency's minor unit; charm endings are not re-applied after conversion. [ASSUMPTION]

**FR-31 Single currency service.** All conversion goes through one service with a stable interface, backed by fixed rates in phase 1.
- FR-31.AC-1: No code outside the currency service multiplies by a rate; a code search or architecture test proves it.
- FR-31.AC-2: Phase 1 rates are hardcoded constants in that service.
- FR-31.AC-3: Replacing the rate source with a live API changes only the service's implementation, not its interface or callers.
- FR-31.AC-4: Tip prices never pass through the currency service (FR-47.AC-2).

### 5.7 Profile (§9)

**FR-32 Identity display.** Display name and avatar from the provider; the mascot face as placeholder.
- FR-32.AC-1: Profile shows the provider's display name and avatar; with no avatar, the mascot placeholder.

**FR-33 Saved addresses.** Multiple addresses, one default, geocoded once on save.
- FR-33.AC-1: A user can add, edit and delete addresses; exactly one is the default whenever at least one exists.
- FR-33.AC-2: On create or edit, the backend geocodes the address once and stores latitude and longitude; viewing addresses or placing orders makes no geocoding call.
- FR-33.AC-3: If geocoding finds no match, the address is not saved and the form says so inline with a retry.
- FR-33.AC-4: Deleting an address used by past orders does not change those orders' stored destination. [ASSUMPTION] Orders keep a snapshot of the address text and coordinates.

**FR-34 Wishlist.** Save products for later, reachable from Profile.
- FR-34.AC-1: A user saves and removes a product from product detail; the wishlist lists saved products and opens their detail.
- FR-34.AC-2: Saving the same product twice keeps one entry.

**FR-35 Notification preferences.** A user turns delivery notifications on or off.
- FR-35.AC-1: With delivery notifications off, the user receives no delivery notifications.
- FR-35.AC-2: The preference is stored on the profile.

### 5.8 Push notifications (§10)

**FR-36 Device registration.** Signed-in users' devices register their FCM token.
- FR-36.AC-1: After permission is granted, the app registers its token with `POST /me/devices`; a token refresh re-registers it.
- FR-36.AC-2: Guests register nothing and receive no notifications.

**FR-37 Delivery notifications.** A notification at each of shipped, out for delivery and delivered.
- FR-37.AC-1: For a user with notifications on and a registered device, one notification arrives for each of the three stages, at or shortly after that stage's timestamp. [ASSUMPTION] "Shortly" means within 15 minutes.
- FR-37.AC-2: No stage notification is sent twice.
- FR-37.AC-3: How the sends are triggered given FR-25.AC-4 (server-side scheduled sends versus on-device scheduling) is decided by Loredan (Architect) at stage 4; the outcome must satisfy FR-37.AC-1 and AC-2.

**FR-38 Deep link.** Tapping a notification opens that order's detail.
- FR-38.AC-1: From a cold start, background or foreground, tapping opens the matching order detail.
- FR-38.AC-2: If the user has since signed out or deleted the account, the tap opens the app in guest mode with no error.

**FR-39 Contextual permission.** Notification permission is asked after the first order, not at launch.
- FR-39.AC-1: Launching the app never shows the OS notification permission dialog.
- FR-39.AC-2: After the user's first successful order (after the tip sheet closes), the app explains the benefit in one line and then requests OS permission; declining causes no further prompts. [ASSUMPTION]

### 5.9 Offline, errors and empty states (§11–§13)

**FR-40 Cache-then-network.** Catalogue screens show cached content at once and refresh in the background.
- FR-40.AC-1: With a warm cache, opening a catalogue screen shows cached data immediately and updates it when the refresh returns.
- FR-40.AC-2: Catalogue cache entries expire after a TTL [ASSUMPTION: 24 hours]; expired entries are still shown offline.
- FR-40.AC-3: Pull-to-refresh forces a fetch on catalogue and order screens.
- FR-40.AC-4: User-scoped caches are cleared on sign-out and account deletion (FR-9, FR-10).

**FR-41 Offline mode.** The app stays usable offline and says what is unavailable.
- FR-41.AC-1: When connectivity is lost, a persistent, unobtrusive offline banner appears; it disappears when connectivity returns.
- FR-41.AC-2: Offline, cached catalogue, cached images, order history and the cart work; checkout and tips show a message that they need a connection.

**FR-42 Error handling.** Never a raw error; always an explanation and a next step.
- FR-42.AC-1: The app shows distinct messages for: no internet, backend unreachable, backend error response, store purchase failed.
- FR-42.AC-2: Every error state offers a retry or another way forward; no screen is a dead end.
- FR-42.AC-3: Errors use inline messaging, not modal alert dialogs, except where an OS sheet is involved.
- FR-42.AC-4: No error message shows a stack trace, status code alone, or server error text.
- FR-42.AC-5: A cancelled tip shows no error (FR-49.AC-4).
- FR-42.AC-6: Where the layout is predictable, loading uses skeletons, not bare spinners.

**FR-43 Empty states.** Every empty state shows a mascot illustration, a friendly line and a clear action.
- FR-43.AC-1: The seven empty states of §13 (guest basket, empty basket, guest orders, no orders, empty wishlist, no search results, no addresses) show the copy and action listed there, localised.

**FR-44 Guest empty-state actions.** The guest basket and orders empty states lead to sign-in.
- FR-44.AC-1: "Create an account" on the guest basket or orders empty state opens the account prompt; after sign-in the user lands on that tab.

### 5.10 Adaptive layout (§14)

**FR-45 Responsive layout.** The app reflows by breakpoints for phones and tablets.
- FR-45.AC-1: Product grids show 2 columns on phones and 4–5 on tablets.
- FR-45.AC-2: On tablets, product listing and detail use a master–detail layout. [ASSUMPTION: phones navigate between screens]
- FR-45.AC-3: Phones and tablets support portrait and landscape (WCAG 2.1 SC 1.3.4); on phones landscape uses the phone layout with reflowed grids, no content lost.
- FR-45.AC-4: No content is hidden behind notches, the dynamic island or system bars.

### 5.11 Tips — "Support Simian" (§21)

**FR-46 Tip entry points.** Guests and users reach the tip sheet after an order, from Settings → "Support Simian", and from About.
- FR-46.AC-1: After each successful order, once the confirmation is shown, the tip sheet opens with the three tip products, priced by the store (FR-47), and a clear "Not now" that closes it at once.
- FR-46.AC-2: The tip sheet never blocks or delays the order or its confirmation.
- FR-46.AC-3: Settings and About open the same sheet for guests and users, with no account prompt.

**FR-47 Store products and prices.** Three consumable products, `simian.tip.3`, `simian.tip.5`, `simian.tip.10`, on both stores; prices come from the store.
- FR-47.AC-1: The app loads the three product IDs from the store and shows each store-localised price string as returned (for example "€3,49").
- FR-47.AC-2: No hard-coded price is shown; tip prices are never converted by the app.
- FR-47.AC-3: If the products cannot be loaded, the entry points show "Tips are unavailable right now" (localised) with a retry, and no prices.
- FR-47.AC-4: Every build environment uses exactly the three IDs above (spec §21.3); they are not per-environment configuration.

**FR-48 Real-money wording and separation.** The tip sheet looks and reads as a real payment, distinct from play cards.
- FR-48.AC-1: The sheet states: "This is a real payment through the App Store / Google Play. It's optional and unlocks nothing." (platform-appropriate store name, localised).
- FR-48.AC-2: Copy says "tip" or "support", never "donation" or "cause".
- FR-48.AC-3: Payment happens only in the native store sheet; play cards and pretend-payment wording never appear on the tip sheet.
- FR-48.AC-4: There are no external payment or donation links anywhere in the app.
- FR-48.AC-5: Tipping unlocks no feature, content or badge.

**FR-49 Purchase outcomes.** Success, pending, decline, cancel and failure are each handled.
- FR-49.AC-1: On success, a thank-you screen with the mascot shows once, then the purchase is finished (iOS) or consumed (Android).
- FR-49.AC-2: On Android every completed tip is consumed within 3 days of purchase (in practice immediately on the next app start at the latest).
- FR-49.AC-3: A pending purchase shows "Waiting for approval…" with no thank-you; the thank-you appears only when the store reports it complete; a pending purchase later declined closes quietly.
- FR-49.AC-4: Cancel returns quietly to the previous screen with no message.
- FR-49.AC-5: A failure shows an inline message with retry.
- FR-49.AC-6: Offline, the entry points explain that tips need a connection.

**FR-50 Purchase listener from launch.** The app listens to store purchase updates from startup.
- FR-50.AC-1: The listener subscribes at app launch, before any screen is shown, independently of the tip screen.
- FR-50.AC-2: A purchase completed while the app was killed, in the background, or via Ask to Buy is finished or consumed and thanked exactly once on the next launch or update.
- FR-50.AC-3: The same transaction is never thanked or consumed twice.

**FR-51 No tip backend.** Tips have no backend endpoint and nothing about them is stored by Simian.
- FR-51.AC-1: No API call is made as part of a tip; the backend and database contain no tip data.
- FR-51.AC-2: The device keeps no tip history beyond what the store SDK needs to finish transactions.

### 5.12 Information screens (§3.1, §18.5, §22)

**FR-52 Photo credits.** Settings has a "Photo credits" screen listing sources and, per image, the creator with a link.
- FR-52.AC-1: The screen is filled from public `GET /credits` and lists each source with its licence and each creator with a link to the source page.
- FR-52.AC-2: It is reachable by guests and users.

**FR-53 Privacy policy and About.** Settings links to the privacy policy and an About screen.
- FR-53.AC-1: The privacy policy opens from Settings and is the same URL as in both store listings.
- FR-53.AC-2: About shows the app name and version, states that purchases are pretend and tips are real, and offers "Support Simian".

### 5.13 App integrity and abuse protection (§22.1)

**FR-54 App integrity once per session.** The app proves it is a genuine build on a genuine device with App Attest (iOS) or Play Integrity (Android), then uses a short-lived integrity token on API calls.
- FR-54.AC-1: The integrity check runs once per app session, not per request.
- FR-54.AC-2: Calls to authenticated (non-public) endpoints without a valid, unexpired integrity token are rejected. Public catalogue reads (FR-8.AC-4) need no token, as spec §22.1 says; they are protected by edge rate limits (FR-56). A device that cannot attest (for example no Play Services) can still browse as a guest (FR-1.AC-1). [ASSUMPTION] The stage-4 ADR may add gating of public reads only with a fallback that keeps FR-1.AC-1 true.
- FR-54.AC-3: When the token expires mid-session, the app obtains a new one transparently and retries the call once.
- FR-54.AC-4: The direct-versus-App-Check choice, token lifetime, whether writes use single-use tokens, and the behaviour on rooted or jailbroken devices are set by the stage-4 ADR; the build meets whatever that ADR records.
- FR-54.AC-5: In dev builds the check can be satisfied by a debug provider so emulators work; prod builds never accept it. [ASSUMPTION]

**FR-55 Per-user rate limits.** Authenticated endpoints are rate-limited per user.
- FR-55.AC-1: A user exceeding the limit gets HTTP 429 with a retry-after hint; the app shows a gentle "slow down" message with retry (FR-42).
- FR-55.AC-2: Limit values are configuration, set by the stage-4 ADR.

**FR-56 Edge rate limits.** Public endpoints are rate-limited at the edge in front of Container Apps.
- FR-56.AC-1: A flood on a public endpoint from one source is throttled at the edge before reaching the API container.
- FR-56.AC-2: Normal browsing by one user never hits the edge limit (load test with a scripted UJ-1).

### 5.14 Catalogue seeding and image pipeline (§16–§19)

**FR-57 Seed CLI.** `simian-seed`, a CLI in the backend workspace, builds and loads the catalogue; it is run by a human or CI, never by the API.
- FR-57.AC-1: The API has no code path that runs seeding.
- FR-57.AC-2: The CLI runs against a chosen environment's database and R2 bucket from configuration, with secrets from the environment or Key Vault, never from the repo.

**FR-58 Deterministic catalogue generation.** 2,000–5,000 brand-free, non-food products across the 8 categories of §17.2, with synthesised prices and ratings.
- FR-58.AC-1: A run produces between 2,000 and 5,000 products, each in one of the 8 top-level categories or their subcategories.
- FR-58.AC-2: Titles follow the attribute + material + item + variant template; descriptions are templated; no title or description contains a name from a maintained brand blocklist. [ASSUMPTION] The blocklist lives with the generator.
- FR-58.AC-3: Template categories `groceries`, `vehicle` and `motorcycle` are excluded; no food or beverage product exists.
- FR-58.AC-4: Prices fall in the per-category band, are biased to the low end, end in `.99` or `.49`, and a subset carries a `discount_percentage`.
- FR-58.AC-5: The RNG is seeded per product ID: two runs produce identical products, prices, ratings and image assignments.
- FR-58.AC-6: Titles and descriptions are generated in each supported language (FR-29.AC-5). [ASSUMPTION]
- FR-58.AC-7: DummyJSON is used for structure only; no DummyJSON or FakeStoreAPI record or image reaches a public build.

**FR-59 Seeded reviews.** The CLI generates plausible reviews and ratings.
- FR-59.AC-1: Each product's `rating_average` and `rating_count` match its seeded reviews.
- FR-59.AC-2: Seeded reviews are deterministic per product ID and contain no real person's name.

**FR-60 Image pipeline.** Category-keyed search, pooled, processed and re-hosted on R2 with attribution.
- FR-60.AC-1: Images are found by the category → query map (§19.2), never by product title; the map is a maintained file.
- FR-60.AC-2: Each sub-category gets a pool of 30–60 images, dealt round-robin to its products; each product has one primary image plus 0–2 extra from the same pool.
- FR-60.AC-3: Each image is resized to 300 px and 1200 px, converted to WebP, stripped of EXIF, and uploaded to `products/{product_id}/{index}.webp`.
- FR-60.AC-4: Each `ProductImage` row stores `cdn_path`, `sort_order`, `source`, `source_url`, `creator_name`, `license` and an `alt_text` generated from category and title.
- FR-60.AC-5: A manual-override CSV (`product_id, image_url`) wins over automatic resolution.

**FR-61 Pipeline safety.** Idempotent, cached, rate-limit aware and verified.
- FR-61.AC-1: Re-running creates no duplicate rows and re-uploads no unchanged image (keyed on source ID).
- FR-61.AC-2: Fetched images are cached locally; a re-run with a warm cache makes no image API calls.
- FR-61.AC-3: Calls to each image source are throttled to the limits recorded for it in `docs/source-register.md`.
- FR-61.AC-4: The verify step fails the run with a non-zero exit and a list of offenders if any product lacks an image or any `cdn_path` does not return HTTP 200.

**FR-62 Image sources.** Only sources that allow re-hosting are used in public builds.
- FR-62.AC-1: Public builds use Pixabay and Openverse results licensed CC0 or Public Domain Mark only; Pexels only if the owner decides OD-3 for it; Burst images only as hand-picked banners with their licence page kept.
- FR-62.AC-2: Lorem Picsum, DummyJSON and FakeStoreAPI images appear only in dev builds.
- FR-62.AC-3: Unsplash is not used.
- FR-62.AC-4: No source is called until its `docs/source-register.md` row is `Approved` (OD-6).

### 5.15 Branding and store presence (§20, §22)

**FR-63 Store listings.** Both store listings present Simian as a complete entertainment app with pretend purchases and optional real tips.
- FR-63.AC-1: App Store texts (name, subtitle, promotional text, keywords, description) and Google Play texts (title, short description, full description) exist, each within the store's character limit.
- FR-63.AC-2: The texts state that purchases are pretend and tips are optional real payments; none uses "demo", "test", "beta" or "trial" to describe the app.
- FR-63.AC-3: The listing uses no third-party marketplace's name, logo or trade dress.
- FR-63.AC-4: The privacy policy URL and the account-deletion URL (FR-10.AC-5) are set in both stores.
- FR-63.AC-5: The store category is Entertainment unless the owner decides OD-5 otherwise.
- FR-63.AC-6: Store assets exist: iOS 1024 px icon, Android adaptive icon, Android notification icon, Play feature graphic, and a screenshot plan.

**FR-64 Brand application.** The app uses the owner-chosen logo (OD-1), the approved palette and licensed fonts.
- FR-64.AC-1: Logo, palette and fonts in the app match `DESIGN.md` from Safta (UX Designer).
- FR-64.AC-2: Every bundled font's licence permits app bundling and is recorded with the app.
- FR-64.AC-3: In-app copy follows the voice rules: anything near a "pay" button says it is pretend, and no fake urgency (no countdowns, "only N left", or pressure wording) appears anywhere.

### 5.16 Environments, infrastructure and operations (§2.1, §2.3, §2.5)

**FR-65 Build flavors and environments.** `ios` and `android` flavors, each buildable for `dev` (local backend) and `prod` (spec v0.7 §2.1).
- FR-65.AC-1: Each environment configures its own API base URL, Firebase project and Maps API key; no value from one environment is compiled into another.
- FR-65.AC-2: Dev-only sources and debug integrity providers are absent from prod builds (FR-54.AC-5, FR-62.AC-2).

**FR-66 Infrastructure as code.** Every Azure resource is defined in Terraform.
- FR-66.AC-1: Terraform defines every resource Simian owns on the shared Creative Sounds resources: the `simian` database, the API container app and its identity, its role assignments and `simian-*` secrets, and (behind a flag that is off) Log Analytics and alerts. The shared resource group, PostgreSQL server, Container Apps environment, Key Vault, registry and state storage are read as data sources and never changed (ADR 0048). Nothing Simian owns is created by hand.
- FR-66.AC-2: An input variable (for example `api_replicas`, default `1`) sets both minimum and maximum replicas.
- FR-66.AC-3: `terraform plan` succeeds for `prod`, with state in the container `simian-tfstate`; only the owner runs `apply` (I-2).

**FR-67 Ansible operations.** Playbooks for backups, read-only users and rotations, for `prod`, acting only on Simian's database, roles and `simian-*` secrets.
- FR-67.AC-1: Playbooks cover on-demand database backup to Azure storage, restore into a new or existing database, and a restore test that proves a backup is usable.
- FR-67.AC-2: Playbooks create, list and remove read-only database roles limited to named tables.
- FR-67.AC-3: Playbooks rotate the application's and read-only users' database passwords, write them to Key Vault and refresh the container app with no downtime.
- FR-67.AC-4: Playbooks renew or replace the API's TLS certificate, update the custom domain binding and report certificates near expiry.
- FR-67.AC-5: Playbooks rotate Key Vault secrets and keys, keep the previous version until the app has switched, then disable it.
- FR-67.AC-6: There is one inventory, `prod`, variables for schedules and retention, and `--check` mode where modules support it; playbooks pass `ansible-lint` and `--syntax-check`.
- FR-67.AC-7: Playbooks connect only to Azure APIs and PostgreSQL (over the owner's VPN, because PostgreSQL and Key Vault are private), never SSH; no secret appears in the repo, inventories or logs; only the owner runs them against a real environment.

## 6. Non-functional requirements

Values marked [ASSUMPTION] are PM defaults for Loredan (Architect) and Eufrosina (QA) to confirm or tune at stage 4.

### Performance and capacity
- **NFR-PF1** [ASSUMPTION] Public catalogue endpoints answer in p95 ≤ 500 ms at launch load on 1 replica, measured at the API.
- **NFR-PF2** [ASSUMPTION] A warm-cache cold start reaches an interactive home screen in ≤ 2 s on a mid-range device.
- **NFR-PF3** Search over 5,000 products returns in p95 ≤ 500 ms using database full-text search (no external search service).
- **NFR-PF4** The map animation and grids scroll without visible jank on a mid-range device. [ASSUMPTION]

### Accessibility (§14.1)
- **NFR-A1** Every text/background colour pair in light and dark themes meets WCAG 2.x AA contrast; state is never conveyed by colour alone.
- **NFR-A2** Text scales with the OS setting; every screen stays usable at 200% with no clipped or overlapping text.
- **NFR-A3** Every interactive element and image has a screen-reader label; flows UJ-1 to UJ-4 are completable with VoiceOver and TalkBack.
- **NFR-A4** Touch targets are at least 44×44 pt (iOS) and 48×48 dp (Android).

### Security
- **NFR-S1** All traffic uses TLS; the API accepts no plain HTTP.
- **NFR-S2** Secrets live in Azure Key Vault (runtime) or the CI secret store; none are in the repo, images, logs or inventories (C-4).
- **NFR-S3** Logs never contain tokens, IP addresses or personal data (C-9, S-9). [ASSUMPTION] Proposal for the stage-4 C-9 allowlist: a keyed hash of the Firebase UID may be logged for correlation; the raw UID may not.
- **NFR-S6** Every external integration in §8 (sign-in providers, Maps and Geocoding, push, integrity, image sources) has a kill switch in configuration the app and API reload without a deploy (S-8, I-9); turning one off degrades only its feature (for example the map falls back to text, FR-27.AC-4).
- **NFR-S4** Every user-scoped endpoint checks ownership; one user can never read or change another user's data.
- **NFR-S5** Accepted risk until v2: the integrity token is a bearer token and can be replayed until it expires; a short lifetime and rate limits contain it.

### Privacy and data protection (§22)
- **NFR-P1** Server-side personal data is limited to: Firebase UID, display name, email and avatar URL from the provider, delivery addresses with coordinates, orders, wishlist, reviews, device push tokens and preferences; after an account deletion, only the temporary FR-10.AC-9 deletion marker (keyed hash of the UID and the deletion time). Guests have no server-side data. Card data and tip purchases are never stored. The only personal data shown publicly is a reviewer's first name and last initial on their reviews (FR-17.AC-1).
- **NFR-P2** A privacy policy is published at a URL listed in both stores and linked in the app.
- **NFR-P3** A data processing record covers every system in §8 that receives personal data: Firebase (Authentication and FCM), Google Sign-In, Facebook Login (Meta), Sign in with Apple, Google Maps Geocoding, APNs and Azure, each with the data sent, purpose, legal basis and retention. The privacy policy names the same recipients. [ASSUMPTION] Owned by Veronel (Security & Compliance), approved by the owner.
- **NFR-P6** The Facebook SDK is configured with automatic app-event logging and advertiser-ID collection off; Simian sends Meta nothing beyond what Facebook Login needs. The Apple privacy label and Data safety form declare the identity data shared with the providers.
- **NFR-P7** [ASSUMPTION] Target audience is 13 and over for the store target-audience and Families declarations (App Store age band, Play target age group), so the app is not "designed for children" and Facebook Login's 13+ minimum holds. This is separate from the 4+ / Everyone content rating, which describes content only.
- **NFR-P4** The Apple privacy label and Google Play Data safety form match NFR-P1; tips are not declared as purchase history.
- **NFR-P5** Account deletion is complete and immediate for the database and Firebase Auth (FR-10). [ASSUMPTION] Database backups age out under the retention set at stage 4; the privacy policy states this.

### Reliability and operations
- **NFR-R1** No dead ends: every failure has a retry or a way forward (FR-42).
- **NFR-R2** [ASSUMPTION] Target availability 99% monthly for the API; a single replica is accepted, and the app stays useful offline during outages.
- **NFR-R3** Backup and restore are proven by the restore-test playbook before launch (FR-67.AC-1).

### Cost (§24)
- **NFR-C1** Runs at hobby scale: 1 API replica, free tiers for Firebase Auth/FCM, Maps SDK and R2 egress; image bytes never pass through the API.
- **NFR-C2** Geocoding is called only when an address is saved or edited (FR-33.AC-2).

### Maintainability
- **NFR-M1** The API is contract-first: an OpenAPI document is the source, and the server and Flutter client are generated or checked against it (C-3).
- **NFR-M2** The currency seam (FR-31) and straight-line route (FR-27) can be replaced by live rates and road routes without data-model changes.

### Localisation
- **NFR-L1** No user-facing string is hard-coded outside localisation files; every locale falls back to English.

## 7. Compliance and store policy

| Item | Requirement | Covered by |
|---|---|---|
| App Store 2.2 (no demos) | Presented as a complete entertainment app everywhere | FR-63.AC-2, FR-53.AC-2 |
| App Store 3.1.1 / Play payments policy | Tips only through store IAP, no external links | FR-47, FR-48.AC-4 |
| App Store 4.8 | Sign in with Apple offered on iOS | FR-4.AC-1 |
| App Store 5.1.1(v) / Play account deletion | In-app deletion plus web URL | FR-10 |
| GDPR | Privacy policy, minimisation, deletion, processing record | NFR-P1–P5 |
| PCI-DSS | Out of scope: no card data collected | FR-22.AC-1, NFR-P1 |
| App Store 1.2 (user-generated content) / Age rating 4+ / Everyone | Reviews are the only user content: filter, report, owner removal and blocking, per-device hiding, published contact; tips gated by store parental controls | FR-17.AC-5–AC-10 |
| Target audience | 13+ for store audience declarations, separate from content rating | NFR-P7 |
| Meta Platform Terms (Facebook Login) | Data-deletion instructions URL; minimal SDK data | FR-10.AC-6, NFR-P6 |
| Sign in with Apple token revocation | Revoke on account deletion | FR-10.AC-7 |
| Licences | Per-image licence and attribution; fonts licensed for bundling; original logo with a trademark check before launch | FR-52, FR-60.AC-4, FR-64.AC-2 |
| External systems | No system is contacted until its source-register row is `Approved` | FR-62.AC-4, §8 |

Veronel (Security & Compliance) re-checks the current guideline text and proposes the TBD S-rules from this section.

## 8. External systems and owner dependencies

Every external system below needs an owner-`Approved` row in `docs/source-register.md`; stories that use a system stay blocked until then (OD-6). The list is the 14 systems of spec §23 plus the three sign-in identity providers of spec §3.3, which §23 does not list but which receive personal data:

| System | Used for | When | Personal data sent | FRs |
|---|---|---|---|---|
| Firebase Authentication | Accounts, token issue | Runtime | Yes (identity) | FR-4, FR-5, FR-8, FR-10 |
| Google Sign-In (Google identity) | Sign-in provider | Runtime | Yes: Google account identity, name, email, avatar | FR-4 |
| Facebook Login (Meta Platforms) | Sign-in provider | Runtime | Yes: Facebook user ID, name, email, avatar; Meta also receives app-event data from its SDK unless disabled | FR-4, FR-10.AC-6 |
| Sign in with Apple (Apple), iOS only, native flow | Sign-in provider | Runtime | Yes: Apple user ID, name and email (possibly a relay address) | FR-4, FR-10.AC-7 |
| FCM / APNs | Delivery notifications | Runtime | Push token | FR-36, FR-37 |
| Google Maps SDK and Geocoding API | Map, address coordinates | Runtime | Delivery address (geocoding) | FR-27, FR-33 |
| Cloudflare R2 | Image hosting | Runtime, seed | No | FR-18, FR-60 |
| Azure | API, PostgreSQL, Key Vault, logging | Runtime, deploy | Yes (hosts user data) | FR-66, FR-67 |
| Apple StoreKit / Google Play Billing | Tips | Runtime | Handled by the store | FR-47–FR-50 |
| Apple App Attest / Google Play Integrity | App integrity | Runtime | No (device attestation) | FR-54 |
| Firebase App Check | Only if chosen at stage 4 | Runtime | No | FR-54.AC-4 |
| Pixabay, Pexels, Openverse, Burst | Product images and banners | Seed / manual | No | FR-60–FR-62 |
| DummyJSON, FakeStoreAPI | Templates, dev fixtures | Seed / dev | No | FR-58.AC-7 |
| Exchange-rate API | Live rates | Phase 2 only | No | FR-31 |

- FR-4 and every story that implements a sign-in provider stay blocked until that provider's row is `Approved`; a provider whose row is not approved is not shown on the account sheet (FR-4.AC-4).
- Draft `Proposed` rows for the three identity providers are in `addendum.md` § "Draft source-register rows" for Veronel (Security & Compliance) to check and the owner to enter; this PRD does not edit the register.
- The Facebook Login SDK's automatic app-event logging and advertiser-ID collection are turned off (NFR-P6).

Owner prerequisites outside the factory (§21.5, §2.3): store agreements, banking and tax forms; the three tip products per store and environment; sandbox and licence tester accounts; the internal testing track upload; the APNs key; three Firebase projects and three Maps keys (one per environment); the Azure subscription; every `terraform apply` and real Ansible run; the trademark search.

## 9. Owner decisions and open questions

| ID | Item | Status / default used in this PRD |
|---|---|---|
| OD-1 | Logo variant | Default: Safta (UX Designer)'s recommendation |
| OD-3 | Pexels as image source | Default: Pixabay + Openverse only |
| OD-4 | Generated product images | Default: no |
| OD-5 | Store category | Default: Entertainment |
| OD-6 | Source-register approvals | Nothing approved; blocks dependent stories |
| OQ-1 | Delivery-notification trigger mechanism given "no background jobs" (FR-37.AC-3) | Architecture decision at stage 4 |
| OQ-2 | Launch languages and currencies (FR-29.AC-5, FR-30.AC-4) | Default: English + Spanish; EUR, USD, GBP |
| OQ-3 | Does app integrity also gate public catalogue reads (FR-54.AC-2)? | Default: no (spec §22.1); edge limits protect them; stage-4 ADR may add gating only with a non-attesting-device fallback |
| OQ-4 | Facebook data deletion: instructions URL or callback endpoint (FR-10.AC-6) | Default: instructions URL; stage-4 ADR |
