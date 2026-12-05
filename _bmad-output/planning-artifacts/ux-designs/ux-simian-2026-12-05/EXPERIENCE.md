---
title: "Simian: EXPERIENCE.md"
status: final
created: 2026-12-05
updated: 2026-12-05
author: Safta (UX Designer)
run: 20261205-190841-full (stage design, step ux, round 1)
sources:
  - _bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/prd.md
  - docs/initial-spec.md (v0.5) §3, §6, §7, §11–§14, §20, §21
companion: DESIGN.md
---

# Simian: EXPERIENCE.md

How Simian works: structure, behaviour, states, copy and accessibility. Visual tokens are in [DESIGN.md](DESIGN.md) and are referenced as `{colors.x}`, `{rounded.x}`, and so on. Requirements are cited by PRD ID (FR-n, NFR-x, UJ-n). When this file and a mock conflict, this file wins.

## Foundation

- **Form factor:** native-feeling mobile app, iOS and Android, phones and tablets, portrait and landscape (FR-45). No web surface except the static privacy and account-deletion pages.
- **UI system:** platform-adaptive. Navigation, sheets, pickers, permission dialogs and the store purchase sheet are platform-native (Cupertino behaviour on iOS, Material 3 on Android); Simian's own components (cards, play cards, empty states) use DESIGN.md tokens on both. Loredan (Architect) picks the framework at stage 4; this spec assumes only that it can render both conventions.
- **Visual identity:** DESIGN.md.
- **Stakes:** consumer, store-reviewed, real money on one path. The overriding UX rule is that **pretend and real money can never be confused** (G-4, CM-1).

## Information Architecture

Four tabs (bottom bar on phones, rail on expanded tablets):

| Tab | Root screen | Children | Guest? |
|---|---|---|---|
| **Shop** | Home: search field, 8-category grid (FR-11) | Subcategory list → Product listing (grid, filters, sort) → Product detail → Reviews (all) → Review composer; Search results (same listing) | Yes |
| **Basket** | Basket lines + subtotal (FR-20) | Checkout (single screen, FR-21) → Confirmation (FR-23) → Tip sheet → Notification opt-in | Guest empty state (FR-43) |
| **Orders** | Order list (FR-28) | Order detail: stage tracker, map, lines, address (FR-27) | Guest empty state |
| **Profile** | Guest: "Settings" header + sign-in row. User: name, avatar (FR-32) | Addresses (list → form), Wishlist, Notifications toggle, Language, Currency, Support Simian (tip sheet), Photo credits, Privacy policy (external browser), About, Sign out, Delete account | Yes (settings part) |

[ASSUMPTION] Settings lives inside the Profile tab, so the spec's "Settings → Support Simian" path is Profile → Support Simian. Guests see the same tab titled "Profile" with only the settings rows and a "Sign in" row at the top.

Surface closure: every PRD journey lands on a surface above (UJ-1 Shop → Basket → Checkout → Confirmation; UJ-2 notification → Order detail; UJ-3 Profile → Support Simian; UJ-4 Profile → Delete account), and every surface is reached by at least one journey or FR.

**Tablet master–detail (FR-45.AC-2).** On medium-landscape and expanded widths, Shop shows the listing on the left and product detail on the right; selecting a card replaces the detail pane without navigation. Orders uses the same pattern (list | detail with map). On compact widths every level is a pushed screen.

**Modal layers.** At most one sheet at a time over a screen. The account sheet, tip sheet and filter sheet are bottom sheets; the OS permission dialog and the native store sheet are the only system modals.

## Voice and Tone

Brand voice: see DESIGN.md › Brand & Style. Microcopy rules:

- **Friendly, short, plain.** One idea per line. Second person. No jargon ("token", "error 500").
- **Pretend is always said near pay.** Every checkout surface carries "Pretend payment — no real money moves." (FR-21.AC-6). The confirm button reads **"Place pretend order"**, never "Pay".
- **Real is always said near the tip.** "This is a real payment through the App Store. It's optional and unlocks nothing." (Google Play on Android, FR-48.AC-1). Use "tip" or "support", never "donation", "cause", "buy" or "pro".
- **No urgency.** No "hurry", "only N left", "ends soon", "last chance", "don't miss". Discounts read as "−20%" with no adjectives.
- **Errors say what happened and what to do.** Pattern: *what* + *next step*. "Can't reach Simian right now. Try again in a moment." [Retry]
- **Mascot humour only in empty and success states**, never in errors about money or accounts.

Copy examples (English source; Spanish via localisation files, NFR-L1):

| Moment | Copy |
|---|---|
| Account sheet, basket | "Create a free account to fill your basket" |
| Account sheet, wishlist / review / address / checkout / notifications | "…to save favourites" · "…to write a review" · "…to save an address" · "…to place a pretend order" · "…to get delivery updates" |
| Account sheet footer | "New here or coming back? It's the same step." |
| Checkout banner | "Pretend payment — no real money moves." |
| Declined card | "Rotten Banana was declined (it always is). Pick another play card." |
| Confirmation | "Order #S-10482 placed! Arriving Tue 8 – Wed 9 Dec. No real money moved." |
| Notification opt-in | "Want a ping when your parcel ships, heads out and arrives?" [Turn on] [Not now] |
| Price changed (FR-21.AC-8) | "Some prices changed since you added them. Check the new total and place your order again." |
| Offline banner | "You're offline. Showing what we saved earlier." |
| Checkout offline | "Checkout needs a connection. Your basket is safe." |
| Tips unavailable | "Tips are unavailable right now." [Try again] |
| Tip pending | "Waiting for approval…" |
| Rate limited (FR-55) | "Whoa, that was fast! Give it a second and try again." [Retry] |
| Delete confirmation | "Delete your account? This erases your profile, addresses, orders, wishlist and reviews. It can't be undone." [Delete account] [Cancel] |
| Empty states | Spec §13 table, verbatim (FR-43.AC-1) |

Notification copy (FR-37): "Your parcel has shipped 📦" · "Your parcel is out for delivery" · "Delivered! Your pretend parcel has arrived." Body: "Order #S-10482". No marketing pushes (PRD §4.2).

## Component Patterns

Behaviour only; visuals are in DESIGN.md › Components.

- **Product card.** Tapping anywhere opens detail. There is no add-to-basket on the card in v1 [ASSUMPTION], which keeps account prompts on one screen. One accessible element: "Woollen striped socks, €4.49, was €5.99, 25% off, rated 4.3 of 5".
- **Product detail.** Swipeable carousel with a page indicator, plus a "3 of 4" label for screen readers. There is a sticky footer with "Add to basket" (primary) and a heart icon button "Save to wishlist". After a successful add, a snackbar says "Added to basket" with "View basket" (auto-dismisses after 4 s; it stays while it has screen-reader focus). Adding again increments quantity (FR-20.AC-1); at 10 the button reads "Max 10 in basket" and is disabled.
- **Gated action (FR-2, FR-3, FR-6).** A guest tap on a gated action opens the account sheet with the action's reason line. Success closes the sheet, completes the pending action and leaves the user on the same screen with the action's normal feedback (for example the "Added to basket" snackbar). Cancel or swipe-down closes the sheet with no change. A provider failure shows an inline message inside the sheet above the buttons ("Couldn't sign in with Google. Try again or pick another option."); a user cancel in the provider shows nothing (FR-4.AC-3). Disabled providers are simply absent (FR-4.AC-5).
- **Filter and sort sheet.** Opened from the listing toolbar ("Filter" with active count, "Sort: Price low–high"). It holds the category (tree, current category preselected), a price range with two numeric fields in the active currency plus a slider, and minimum rating as chips (Any, 3★+, 4★+). It has "Show N results" and "Clear all" (FR-15.AC-4). Active filters also show as removable chips above the grid.
- **Search.** The field on Home opens the search screen with recent queries (on device only). Submit shows results in the listing pattern, so filters and sort apply (FR-14.AC-2).
- **Quantity stepper.** − / value / + with 48 dp targets. At 1, the − button becomes a trash icon "Remove". Changes apply at once and the subtotal updates live (FR-20.AC-2) with a polite screen-reader announcement "Subtotal €23.45".
- **Checkout (single scrolling screen).** Sections: 1) Items (collapsed summary, expandable), 2) Deliver to (default address card + "Change" → address picker sheet with "Add address"), 3) Play card (a horizontal carousel of 4 play cards; Rotten Banana is last), 4) Total. A sticky footer holds the Pretend badge, the total and "Place pretend order". The button is disabled until an address and a card are selected, with the hint "Choose a delivery address" / "Choose a play card" (FR-21.AC-2). On tap it shows an in-button spinner and ignores repeat taps; the idempotency key prevents duplicates (FR-21.AC-5).
- **Tip sheet.** The three options appear as store prices load (skeleton rows while loading). Tapping an option hands off to the native store sheet. Outcomes per FR-49: success → thank-you sheet once; pending → the sheet shows "Waiting for approval…" and can be closed; cancel → back to the tip sheet silently; failure → inline message + "Try again". "Not now" closes at once (FR-46.AC-1).
- **Order detail.** The stage tracker re-evaluates on a timer at the next boundary, so it updates live without refresh (FR-26.AC-3). The map auto-fits origin and destination; the marker animates from its last position to the current position on open (1 s), then moves continuously. Below are the delivery window, lines (from snapshots), the total in the order's currency and the address snapshot.
- **Review composer.** 5 star buttons (each a labelled button "3 stars") and a multi-line comment with a counter "212 / 1000". Validation errors (range, length, objectionable words, FR-17.AC-3/AC-7) appear inline under the field: "Please keep it friendly — some words aren't allowed." If the user already reviewed the product, the composer opens pre-filled with "Update review" (FR-17.AC-4).
- **Review overflow menu (⋯).** "Report review" (confirmation snackbar "Thanks, we'll take a look") and "Hide reviews from this person" (hides immediately with an "Undo" snackbar; persists on device, FR-17.AC-9). Report needs an account (it is a user action, FR-17.AC-5); Hide does not.
- **Address form.** Fields: name, street, city, postcode, country (picker), "Make default" switch. On save the backend geocodes; if there is no match, an inline message under the street field reads "We couldn't find this address on the map. Check it and try again." [Save] (FR-33.AC-3). A swipe or overflow menu offers delete; deleting the default makes the next one default.
- **Language and currency.** Native list pickers. A change applies immediately without restart; currency changes reprice every visible price and the basket subtotal.

## State Patterns

Every screen designs all five states. There is never a blank screen and never a dead end (NFR-R1).

| State | Pattern |
|---|---|
| **Loading (predictable layout)** | Skeletons matching the final layout (grid cards, detail, order rows); shimmer off under Reduce Motion (FR-42.AC-6) |
| **Loading (action)** | In-button spinner; the button keeps its width; the label is announced as "Placing order…" |
| **Cached / stale** | Cached content shows at once; a quiet refresh happens in place (FR-40.AC-1). Offline order screens show "Last updated 3 Dec, 14:20" under the title (FR-28.AC-3) |
| **Empty** | Mascot + §13 line + one action (FR-43). Guest basket/orders: "Create an account" opens the account sheet; after sign-in the user stays on that tab (FR-44) |
| **Error (screen)** | Inline panel in content area: icon + message + "Try again" (+ secondary "Go to Home" when the retry is unlikely to help). Distinct copy for: no internet, can't reach Simian, something went wrong on our side, store purchase failed (FR-42.AC-1) |
| **Error (field/action)** | Inline text in `{colors.danger}` + error icon under the field or above the button; focus moves to the first error and it is announced |
| **Offline** | Persistent banner (DESIGN.md); network-only actions (checkout, tip, review submit, address save) show "needs a connection" inline instead of failing (FR-41.AC-2) |
| **Partial failure** | One broken image → fallback tile; the grid keeps working (FR-19.AC-2). Map fails → stage + window as text with "Retry map" (FR-27.AC-4) |

Modal alert dialogs are used only for delete-account confirmation and the sign-out confirmation [ASSUMPTION], plus OS sheets (FR-42.AC-3).

## Interaction Primitives

- **Tap** for everything essential; no gesture-only actions. Swipe-to-delete on address and basket rows always has a visible button equivalent.
- **Pull to refresh** on listings, order list and order detail (FR-40.AC-3).
- **Infinite scroll** with a skeleton row at the end; at the end of results "That's everything" (FR-12.AC-1).
- **Bottom sheets** dismiss by swipe-down, scrim tap, or the explicit close / "Not now" button.
- **Back** follows the platform: iOS swipe-back and Android system back. Android back closes an open sheet first.
- **Motion.** 200–300 ms standard easing. The parcel marker moves continuously; under Reduce Motion it jumps to the current position without animation, and skeleton shimmer and the play-card tilt are turned off.
- **Haptics.** A light tick on add to basket and on play-card selection. A success haptic on order placed. None on errors.
- **Deep links.** A notification tap opens Orders → that order's detail from any app state. If the order isn't the signed-in user's, or the user is signed out, it opens Home in guest mode silently (FR-38).

## Accessibility Floor

WCAG 2.2 AA basics (team fact) plus NFR-A1–A4:

- **Labels.** Every interactive element and image has a screen-reader label; product images use `alt_text` (FR-19.AC-3); decorative mascot art is hidden from screen readers, except on empty states, where it is part of the message group.
- **Targets.** At least 44×44 pt on iOS and 48×48 dp on Android, including stars, stepper, chips and the carousel's dots (which also have swipe and label alternatives).
- **Text scaling** to 200%: layouts reflow into a single column; the sticky checkout footer stacks the total above the button; tab labels may wrap to two lines, never ellipsize.
- **Not colour alone.** Stage, selection, errors, discounts and the declining card all carry an icon, text or pattern.
- **Focus order** follows the reading order; when a sheet opens, focus moves to its title; when it closes, focus returns to the trigger. Errors are announced (live region / accessibility announcement).
- **Announcements:** "Added to basket", subtotal changes, "Order placed", stage changes on an open order detail, tip outcomes.
- **Map.** The map has a text equivalent always visible: the stage, "About 60% of the way from the Riverside warehouse to your address" and the window. The map itself is one labelled element; it is not a focus trap.
- **Journeys UJ-1 to UJ-4** must be completable with VoiceOver and TalkBack (NFR-A3); Eufrosina (QA) tests them as part of the E2E plan.
- **Orientation:** every screen works in both orientations (FR-45.AC-3).

## Key Flows

### Flow A: Ana's first pretend order (UJ-1, FR-1–FR-6, FR-20–FR-23, FR-39, FR-46)

Ana, on the bus, first launch, one hand on the rail.

1. The app opens straight to Shop/Home. There is no sign-in, onboarding or permission prompt (FR-1.AC-1, FR-39.AC-1).
2. She taps **Home & Living** → **Lighting**, or types "lamp" in search. The results grid is 2 columns.
3. Filter → "4★+" → "Show 38 results". A chip "4★+ ✕" appears above the grid.
4. She opens "Soft linen bedside lamp", swipes the carousel and reads two reviews.
5. She taps **Add to basket**. The account sheet rises: "Create a free account to fill your basket", with Apple / Google / Facebook buttons.
6. Sign in with Apple completes (Face ID). The sheet closes; she is still on the lamp; the snackbar says "Added to basket", and the Basket tab badge shows 1.
7. Basket → **Checkout**. There is no address yet, so the "Deliver to" section shows "Add address". She fills the form and saves; the address is geocoded and preselected.
8. She swipes the play cards and picks "Jungle Gold". The footer shows: PRETEND · €24.98 · **Place pretend order**.
9. **Climax:** she taps it. The button spins briefly, then the confirmation fills the screen: the mascot waving from a parcel, "Order #S-10482 placed!", "Arriving Tue 8 – Wed 9 Dec", "No real money moved."
10. About 600 ms later the tip sheet rises over the confirmation: three store prices and **Not now**. She taps Not now; the confirmation is still there (FR-23.AC-2).
11. The notification opt-in card appears in place on the confirmation (not a sheet): "Want a ping when your parcel ships…?" She taps **Turn on**, and the OS dialog follows (FR-39.AC-2).
12. "View order" goes to Order detail; "Keep shopping" goes to Home. The basket is now empty (FR-20.AC-5).

### Flow B: Ana watches the parcel (UJ-2, FR-26–FR-28, FR-38)

1. Day 2, 09:12: a push arrives: "Your parcel is out for delivery".
2. She taps it from the lock screen. The app cold-starts directly into Order detail for #S-10482.
3. **Climax:** the tracker shows "Out for delivery" filled, and on the map the little box-with-ears glides along the green line from the Riverside warehouse toward her street.
4. Later, in flight mode, she reopens the order. The offline banner appears; the order shows "Last updated 09:12" and the cached map tiles if available, or the text fallback "About 80% of the way" with "Retry map".

### Flow C: Radu tips as a guest (UJ-3, FR-46–FR-50)

1. Radu, never signed in, opens Profile → **Support Simian**. There is no account prompt.
2. The tip sheet loads: skeleton rows, then "€3,49 · Small tip", "€5,49 · Medium tip", "€10,99 · Big tip", exactly as the store returned them. The real-payment line is under the title.
3. He taps Medium; the native store sheet appears; he confirms with Face ID.
4. **Climax:** the thank-you sheet shows: the mascot in a bowtie, "Thank you! That means a lot." It shows once; the purchase is finished/consumed (FR-49.AC-1). Nothing is unlocked and nothing changes elsewhere in the app.
5. Variant, Ask to Buy: the sheet shows "Waiting for approval…"; he closes it. When the approval arrives later, the thank-you shows on the next launch, once (FR-50.AC-2).

### Flow D: Ana leaves (UJ-4, FR-10)

1. Profile → **Delete account** (bottom of list, `{colors.danger}` text).
2. A confirmation dialog lists exactly what is erased and that it can't be undone.
3. She taps **Delete account**; the button spins; the network call runs.
4. **Climax:** the app returns to Home as a guest; a snackbar says "Your account and data are deleted." The catalogue is still there, and Basket and Orders show the guest empty states.
5. If deletion fails, an inline error on the dialog says "Couldn't delete your account. Try again." [Try again]; nothing is half-deleted from the user's view.
6. Variant, second device: Ana was also signed in on her tablet. Its next authenticated call gets 401 (FR-10.AC-9); the app handles it as a sign-out (FR-9): user caches are cleared, the app returns to guest mode and a snackbar says "You've been signed out." No account is recreated and no error dialog appears.

## Money Separation (product-specific)

This is a checklist Safta (UX Designer) reviews against FR-22.AC-3 and FR-48 in every story that touches checkout or tips:

1. Play cards and the Pretend badge never appear on, near or behind the tip sheet. The tip sheet opens over the confirmation only after the confirmation is rendered, and the confirmation's play-card art is not visible behind the scrim (the confirmation shows the mascot and parcel, not the card).
2. The tip sheet never uses `play-*`, `banana` or the mascot (except the post-purchase thank-you).
3. Pretend actions say "pretend"; real actions say "real payment". No surface mixes the two words.
4. Tip prices come only from the store; basket prices come only from the currency service (FR-31.AC-4). They are never shown side by side.
5. The tip sheet always has "Not now", has no timer, and appears automatically at most once per order (FR-46.AC-1). Recommendation for CM-2, not yet in force: skip the automatic sheet when one was already shown in the last 24 h. This is stricter than FR-46.AC-1 and needs Onofrei (PM)'s sign-off (UX-OQ-2).

## Responsive & Platform

- **iOS:** large titles on tab roots; swipe-back; SF Symbols for system icons; Sign in with Apple first in the account sheet (FR-4.AC-1).
- **Android:** Material 3 top app bar; predictive back; Material Symbols; the themed monochrome adaptive icon and notification icon from the chosen logo; no Sign in with Apple: the sheet offers Google and Facebook only (FR-4.AC-2).
- **Tablets:** navigation rail at expanded widths; master–detail as in IA; sheets become centred dialogs (max 560 dp wide) on expanded widths.
- **Landscape phones:** same layout, reflowed grid (3 columns), and the sticky footers stay visible (FR-45.AC-3).

## Store Presence (FR-63, spec §20)

Draft texts, within limits. Final review is in the store-listing story.

- **App Store name (30):** "Simian: Pretend Shopping"
- **Subtitle (30):** "Shop for fun. Pay nothing."
- **Promotional text (170):** "Fill a basket, check out with a toy play card and watch your pretend parcel cross the map. No real money for orders, ever. Tips to the developer are optional."
- **Keywords (100):** "shopping,pretend,play,basket,parcel,tracking,browse,deals,toy,simulator,cart,fun,relax"
- **Play title (30):** "Simian: Pretend Shopping"; **short description (80):** "Browse, fill a basket and track a pretend parcel. Shopping fun, no real money."
- **Description (both):** opens with the core loop; one paragraph saying "Every purchase is pretend: you pay with toy play cards and nothing ships." One paragraph saying "Optional tips are real payments through the App Store / Google Play and unlock nothing." No "demo", "test", "beta" or "trial" (FR-63.AC-2).
- **Screenshot plan (6, phone and tablet):** 1 Home categories; 2 Product detail; 3 Checkout with play cards + Pretend badge; 4 Confirmation "No real money moved"; 5 Order map tracking; 6 Empty state with the mascot. Captions in the voice above. The tip sheet is not shown in screenshots [ASSUMPTION].
- **Assets:** iOS 1024 px icon, Android adaptive icon (foreground = Peek mark, background = `{colors.banana}`), monochrome notification icon (ears + basket silhouette), Play feature graphic 1024×500 (mascot pushing a parcel along a route line on cream).

## Open Questions

| ID | Question | Blocking? | Default used |
|---|---|---|---|
| UX-OQ-1 | Logo choice (OD-1) | No | Peek |
| UX-OQ-2 | Limit the automatic post-order tip sheet to once per 24 h (stricter than FR-46.AC-1)? | No | Show after every order as the PRD says, until the PM confirms; the 24 h rule is the recommendation |
| UX-OQ-3 | Fredoka + Nunito as the bundled fonts | No | Yes |
