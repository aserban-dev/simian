# Epic 10 Context: Support Simian (tips) and information screens

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

Anyone, guest or signed in, can tip $3, $5 or $10 through the native store (StoreKit on iOS, Play Billing on Android). The tip is clearly separate from the pretend checkout. Anyone can also read photo credits, the privacy policy and About. Tips are real money, so correctness matters: every completed purchase is finished or consumed and thanked exactly once, even if the app was closed.

## Stories

- Story 10.1: Credits contract (`GET /credits`)
- Story 10.2: Credits API
- Story 10.3: Information screens (credits, privacy link, About)
- Story 10.4: Purchase listener and store adapters
- Story 10.5: Tip sheet and entry points

## Requirements & Constraints

- Three consumable products with fixed IDs on both stores: `simian.tip.3`, `simian.tip.5`, `simian.tip.10`. They are identical in every environment and are not flavor config.
- Prices are the store-localised strings exactly as returned. Never hard-code or convert them, and never route them through the currency service. If the products fail to load, show "Tips are unavailable right now" with a retry and no prices.
- The purchase listener subscribes at app launch, before any screen is shown, independently of the tip screen.
- A purchase completed while the app was killed, in the background, or via Ask to Buy is finished (iOS) or consumed (Android) and thanked exactly once on the next launch. The same transaction is never thanked or consumed twice.
- Android consumption must happen within 3 days of purchase (in practice at the next start). The success metric is 0 automatic Google refunds for unconsumed purchases.
- Outcomes:
  - Success shows a mascot thank-you once, then finishes or consumes the purchase.
  - Pending shows "Waiting for approval…" with no thank-you. A pending purchase later declined closes quietly.
  - Cancel returns quietly with no message.
  - Failure shows an inline message with retry.
  - Offline, the entry points explain that tips need a connection.
- No tip backend: no API call is made for a tip, and the backend and database hold no tip data. The device keeps nothing beyond what the store SDK needs to finish transactions.
- Wording: say "tip" or "support", never "donation" or "cause". The sheet states that this is a real payment through the App Store or Google Play, that it is optional and that it unlocks nothing. There are no external payment links, and tipping unlocks no feature or badge. Payment happens only in the native store sheet.
- The tip sheet shares no visual element with play cards. It is plain and serious, with skeleton rows while prices load and a "Not now" that closes it at once.
- Entry points: after each order, over the confirmation without blocking or delaying it; Profile → Support Simian; About. All work for guests with no account prompt.
- Credits (10.1–10.3): public `GET /credits` returns sources with licence and creators with source-page links, cursor-paginated and built from `product_images` rows. The privacy policy opens in the external browser. About shows name, version, that purchases are pretend and tips are real, "Support Simian" and the support contact.

## Technical Decisions

- The listener lives in `mobile/lib/main.dart` and subscribes before `runApp`. The tip feature is in `mobile/lib/features/tip/` (`data/` for 10.4, `ui/` for 10.5).
- The store SDK is the `in_app_purchase` package. The adapters are `mobile/lib/core/integrations/tips_apple/` and `tips_google/`.
- Integration gating (AD-21): `contract/client-integrations.yaml` maps `tips_apple` to the register row `app_store_billing` and `tips_google` to `google_play_billing`. `tips.enabled` needs both adapters. `GET /config` forces the key false unless the rows are `Approved`.
  - `mobile/lib/core/integrations/integration_gate.dart` already has the `Adapter.tipsApple` and `Adapter.tipsGoogle` entries, and a provider SDK may only start when `IntegrationGate` allows it.
  - Check the gate before starting the listener or touching store SDKs, and fail closed. Do not edit `docs/source-register.md` Status cells.
- AD-11 (offline-first Drift) does not apply to tips. Tips must not use the catalogue or user Drift scopes for history. Keep only what the SDK needs, such as dedup of transaction IDs if required.
- A lint test must fail if anything under `features/tip` imports the generated API client (FR-51). `mobile/packages/simian_api/` is never hand-edited. The credits endpoint (10.1) goes into `backend/openapi/simian.yaml` first and the client is regenerated.
- Errors map through the single `core/errors` mapper, and all copy goes in en/es ARB files. A grep test fails on "donation" and on urgency wording.

## UX & Interaction Patterns

- Tip sheet: three tip rows with store prices, a skeleton while loading, an inline error with retry, a real-payment line, "Not now" and a thank-you screen with the mascot. It honours Reduce Motion.
- Opening after an order must never block the order confirmation, and closing it leaves the confirmation in place.

## Cross-Story Dependencies

- 10.4 depends on 2-6 (the mobile integration gate). 10.5 depends on 10.4, on 5-6 (checkout, for the post-order entry) and on 10.3 (Profile/About).
- 10.1 → 10.2 → 10.3 form the credits chain. 10.2 depends on 1-4 and 10.3 on 1-6.
- The tip flow and the credits chain are independent of each other.
