---
status: final
stepsCompleted: [1, 2, 3, 4]
inputDocuments:
  - _bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/prd.md
  - _bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/addendum.md
  - _bmad-output/planning-artifacts/architecture/architecture-simian-2026-12-05/ARCHITECTURE-SPINE.md
  - _bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/DESIGN.md
  - _bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/EXPERIENCE.md
author: Onofrei (PM)
run: 20261205-190841-full (stage breakdown, step epics, round 1)
created: 2026-12-05
---

# simian - Epic Breakdown

## Overview

This document breaks the simian PRD, the UX design contract (DESIGN.md + EXPERIENCE.md) and the architecture spine into epics and stories. Acceptance criteria cite the PRD criterion they implement (`FR-n.AC-m`) and the architecture rule that governs them (`AD-n`); the cited text is the full requirement and is not repeated here. Every story has one fenced `yaml` block that Zamolxe (Orchestrator) parses (spine AD-15 of the factory): `key`, `title`, `depends_on`, `touches`, `sources`.

Conventions used below:

- **Contract stories.** Every change to `backend/openapi/simian.yaml` (the contract, AD-3) and the regenerated client `mobile/packages/simian_api/` is its own story; the stories that implement or call the endpoints depend on it.
- **Sources.** `sources` lists the domains the story's shipped code contacts, as they would appear in the Domain column of `docs/source-register.md`. The register has no rows yet, so every story with a non-empty `sources` list stays blocked until the owner approves those rows (OD-6). Tests use fakes and contact nothing.
- **Size.** Each story is about a day of work for Marghioala (Developer) or Pacala (DevOps).

## Requirements Inventory

### Functional Requirements

The full text and acceptance criteria are in the PRD §5; this list is the index the coverage map uses.

FR-1 Guest access · FR-2 Account-gated actions · FR-3 Account prompt · FR-4 Sign-in providers (Google and Facebook; Apple on iOS only; per-provider kill switch; register-gated) · FR-5 Lazy account creation · FR-6 Resume the started action · FR-7 Carry device preferences · FR-8 Token validation · FR-9 Sign out · FR-10 Account deletion (incl. deletion marker, Firebase deletion retry, Apple revocation, web deletion page, Meta instructions URL) · FR-11 Category browsing · FR-12 Product listing · FR-13 Product detail · FR-14 Search · FR-15 Filters · FR-16 Sorting · FR-17 Reviews (write, report, moderate, block, hide, word filter, support contact) · FR-18 CDN delivery · FR-19 Client image handling · FR-20 Cart · FR-21 Checkout flow · FR-22 Play cards · FR-23 Order confirmation · FR-24 Order record · FR-25 Stage timestamps up front · FR-26 Current stage on device · FR-27 Map tracking · FR-28 Order history · FR-29 Language · FR-30 Currency · FR-31 Single currency service · FR-32 Identity display · FR-33 Saved addresses · FR-34 Wishlist · FR-35 Notification preferences · FR-36 Device registration · FR-37 Delivery notifications · FR-38 Deep link · FR-39 Contextual permission · FR-40 Cache-then-network · FR-41 Offline mode · FR-42 Error handling · FR-43 Empty states · FR-44 Guest empty-state actions · FR-45 Responsive layout · FR-46 Tip entry points · FR-47 Store products and prices · FR-48 Real-money wording and separation · FR-49 Purchase outcomes · FR-50 Purchase listener from launch · FR-51 No tip backend · FR-52 Photo credits · FR-53 Privacy policy and About · FR-54 App integrity once per session · FR-55 Per-user rate limits · FR-56 Edge rate limits · FR-57 Seed CLI · FR-58 Deterministic catalogue generation · FR-59 Seeded reviews · FR-60 Image pipeline · FR-61 Pipeline safety · FR-62 Image sources · FR-63 Store listings · FR-64 Brand application · FR-65 Build flavors and environments · FR-66 Infrastructure as code · FR-67 Ansible operations

### NonFunctional Requirements

NFR-PF1 catalogue p95 ≤ 500 ms · NFR-PF2 warm cold start ≤ 2 s · NFR-PF3 search p95 ≤ 500 ms with PostgreSQL FTS · NFR-PF4 no jank · NFR-A1 WCAG AA contrast, not colour alone · NFR-A2 200% text · NFR-A3 screen-reader labels, UJ-1–UJ-4 with VoiceOver/TalkBack · NFR-A4 touch targets · NFR-S1 TLS only · NFR-S2 secrets in Key Vault/CI store · NFR-S3 no tokens, IPs or personal data in logs · NFR-S4 ownership checks · NFR-S5 accepted bearer-token risk · NFR-S6 kill switch per external integration · NFR-P1 personal-data allowlist · NFR-P2 privacy policy · NFR-P3 data processing record · NFR-P4 privacy label / Data safety · NFR-P5 deletion completeness · NFR-P6 Facebook SDK minimal data · NFR-P7 audience 13+ · NFR-R1 no dead ends · NFR-R2 99% availability · NFR-R3 restore proven · NFR-C1 hobby cost · NFR-C2 geocode on save only · NFR-M1 contract-first · NFR-M2 replaceable currency and route seams · NFR-L1 no hard-coded strings

### Additional Requirements

From the architecture spine (each is a story or an AC below):

- AD-1 Stack and layout: Flutter (flavors ios/android × dev/staging/prod), Rust Cargo workspace (axum, tokio, sqlx, tracing), PostgreSQL 17, Terraform (Azure) + Ansible; top level `mobile/`, `backend/`, `terraform/`, `ansible/`, each with a `CLAUDE.md`. No starter template; the scaffold stories bind current stable versions with a web check (spine "Deferred").
- AD-2 Hexagonal crates `domain` ← `api`/`store`/`integrations`, `seed` binary; one owning store module per table; dependency-direction test.
- AD-3 Hand-written OpenAPI 3.0.3 at `backend/openapi/simian.yaml`; generated `dart-dio` client in `mobile/packages/simian_api/`; route-set test; response-schema validation in integration tests; problem+json errors.
- AD-4 Money as EUR minor units; `domain::currency` and `core/currency` share `currency-vectors.json`; lint test against rate multiplication elsewhere.
- AD-5/AD-6 `AuthUser` extractor with JWKS, HMAC deletion marker and advisory lock; `DELETE /me` single transaction plus jobs.
- AD-7 In-process job runner on `jobs` table with per-kind semantics and reaper.
- AD-8 Stage and position are pure functions in `mobile/lib/core/delivery/`; `domain::delivery::plan`.
- AD-9 Idempotent, server-priced `POST /orders` (409 `price_changed`, 402 `card_declined`).
- AD-10 Translation rows, FTS with GIN, keyset cursors only.
- AD-11 One Drift DB with `catalogue` and `user` scopes; `UserSession` owns sign-in/out and clearing; purchase listener before `runApp`; strings only in ARB.
- AD-12 Error `code` enum mapped in `core/errors`.
- AD-13 Firebase App Check (App Attest / Play Integrity; debug provider dev-only); server layer on non-public routes.
- AD-14 Per-user token bucket in process; Cloudflare per-IP rule; ingress limited to Cloudflare IPs plus `X-Origin-Auth`.
- AD-15 `flags` table, `GET /config`, `simian-seed flags set`; complete key families.
- AD-16 `OutboundClient`: register approval embedded at build, switch/block/hold checks, pinned hosts, timeouts, backoff, per-system holds; `dev-sources` feature.
- AD-17 Azure Container Apps + PostgreSQL Flexible Server per environment; ACR by digest; Key Vault via managed identity; Log Analytics; `/healthz`, `/readyz`; Terraform state bootstrap.
- AD-18 Review/rating/device tables, single `recompute_rating` writer, `reviewer_key`, unique device token reassignment.
- AD-19 `system_blocks`, `system_throttle_events`, owner alerts, `simian-seed systems unblock`, seed exit code 3.
- AD-20 Sign in with Apple on iOS only (native); revocation on the device through FlutterFire `revokeTokenWithAuthorizationCode` before `DELETE /me`; no Apple token, endpoint or job on the server (ADR 0046).
- AD-21 `IntegrationGate` on mobile from generated `approvals.g.dart` and `contract/client-integrations.yaml`; no SDK self-start; manifest/Info.plist build test.
- Conventions: UUID v7 ids, v5 product ids, `SIM-` order numbers, RFC 3339 UTC, C-9 log-field allowlist, forward-only sqlx migrations run at startup under an advisory lock.
- Deploys from GitHub Actions: `dev` automatic, `staging`/`prod` behind manual approval (I-7).

### UX Design Requirements

- UX-DR1: Theme tokens from DESIGN.md (colours light/dark, typography with licensed bundled fonts, spacing, shapes, elevation) delivered through one theme in `core/ui`; an automated contrast test checks every text/background pair (NFR-A1, SM-6).
- UX-DR2: Four-tab IA (Shop, Basket, Orders, Profile; bottom bar on phones, rail on expanded tablets); Settings rows live in Profile, guests see the settings part with a "Sign in" row.
- UX-DR3: Tablet master–detail for Shop (listing | detail) and Orders (list | detail with map) on medium-landscape and expanded widths; pushed screens on compact.
- UX-DR4: At most one bottom sheet at a time (account, tip, filter); OS permission and native store sheet are the only system modals; alert dialogs only for delete-account and sign-out confirmation.
- UX-DR5: Product card as one accessible element with no add-to-basket; product detail sticky footer with "Add to basket" + wishlist heart; "Added to basket" snackbar with "View basket"; "Max 10 in basket" at the limit.
- UX-DR6: Account sheet with action-specific reason line, footer "New here or coming back? It's the same step.", inline provider-failure message, silent cancel, disabled providers absent.
- UX-DR7: Filter and sort sheet (category tree, price fields + slider in active currency, rating chips, "Show N results", "Clear all") and removable active-filter chips; search screen with on-device recent queries.
- UX-DR8: Quantity stepper (48 dp, trash at 1, live subtotal announcement).
- UX-DR9: Single-screen checkout (items, deliver to + address picker sheet, play-card carousel with Rotten Banana last, total), sticky footer with Pretend badge and "Place pretend order", disabled hints, in-button spinner ignoring repeat taps.
- UX-DR10: Tip sheet with skeleton rows while store prices load, outcome handling per FR-49, "Not now"; styled with no visual element shared with play cards (Money Separation section).
- UX-DR11: Order detail stage tracker that re-evaluates at the next boundary, auto-fit map, marker animation (1 s then continuous; jump under Reduce Motion), text equivalent "About 60% of the way from …".
- UX-DR12: Review composer (5 labelled star buttons, counter "212 / 1000", inline validation, "Update review" when one exists) and review overflow menu (Report with account; Hide with Undo, no account).
- UX-DR13: Address form fields (name, street, city, postcode, country picker, "Make default"), inline geocode-no-match message, delete via swipe or overflow, next address becomes default.
- UX-DR14: Five designed states per screen: skeletons (shimmer off under Reduce Motion), in-button action loading, cached/stale with "Last updated …", empty states with mascot and §13 copy, inline error panels with distinct copy for the four FR-42.AC-1 cases, offline banner, partial-failure fallbacks.
- UX-DR15: Interaction primitives: no gesture-only actions, pull to refresh, infinite scroll ending "That's everything", platform back (Android back closes sheet first), 200–300 ms motion, haptics on add/select/order placed only.
- UX-DR16: Voice and copy table from EXPERIENCE.md (checkout banner, declined card, confirmation, opt-in, price changed, offline, rate limited, delete confirmation, notification texts) in ARB files, English and Spanish.
- UX-DR17: Accessibility floor: labels, 44 pt / 48 dp targets, 200% reflow (stacked checkout footer, wrapping tab labels), not colour alone, focus to sheet title and back to trigger, announcements list, map not a focus trap.
- UX-DR18: Store presence assets and texts per EXPERIENCE.md › Store Presence and DESIGN.md › Logo (OD-1).

### FR Coverage Map

| FR | Story keys |
|---|---|
| FR-1 | 1-6, 4-5 |
| FR-2, FR-3, FR-6 | 4-5 |
| FR-4 | 4-5, 4-6, 4-7 |
| FR-5, FR-8 | 4-2 |
| FR-7, FR-9 | 4-8 |
| FR-10 | 9-1, 9-2, 9-3, 9-4 |
| FR-11, FR-12, FR-13 | 1-4, 1-6 |
| FR-14, FR-15, FR-16 | 3-2, 3-4 |
| FR-17 | 8-4, 8-5, 8-6 |
| FR-18, FR-19 | 1-4, 1-6, 11-3 |
| FR-20 | 5-2 |
| FR-21, FR-22, FR-23 | 5-5, 5-6 |
| FR-24, FR-25 | 5-5 |
| FR-26, FR-27, FR-28 | 6-1, 6-2, 6-3 |
| FR-29, FR-30, FR-31 | 3-3, 3-5, 4-8 |
| FR-32, FR-35 | 8-3 |
| FR-33 | 5-3, 5-4 |
| FR-34 | 8-2, 8-3 |
| FR-36, FR-37, FR-38, FR-39 | 7-2, 7-3 |
| FR-40, FR-41 | 3-6 |
| FR-42, FR-43, FR-44 | 3-7, 4-5 |
| FR-45 | 3-8 |
| FR-46–FR-51 | 10-4, 10-5 |
| FR-52, FR-53 | 10-2, 10-3 |
| FR-54 | 4-3, 4-9 |
| FR-55 | 4-4 |
| FR-56 | 12-2 |
| FR-57 | 1-5, 11-1 |
| FR-58, FR-59 | 11-1, 11-2 |
| FR-60, FR-61, FR-62 | 11-3, 11-4, 11-5 |
| FR-63 | 13-1 |
| FR-64 | 1-7, 13-1 |
| FR-65 | 1-2, 12-4 |
| FR-66 | 12-1, 12-2 |
| FR-67 | 12-6, 12-7, 12-8 |
| NFR-S6 (kill switches) | 2-2, 2-3, 2-6 |
| NFR-P2–P4, NFR-P6–P7 | 9-4, 13-2 |
| NFR-A1–A4, SM-2 | 1-7, 13-3 |

## Epic List

1. **Walking skeleton: a guest browses the catalogue.** Backend, contract, mobile app, a deterministic fixture catalogue and the brand theme, end to end.
2. **External-system guardrails and kill switches.** Config flags, the outbound client, blocks and holds, the job runner and the mobile integration gate, before any external system is called.
3. **Shopping as a guest: search, currency, language, offline and polish.**
4. **Accounts: sign in only when needed.**
5. **Basket and pretend checkout.**
6. **Orders and delivery tracking.**
7. **Delivery notifications.**
8. **Profile, wishlist and reviews.**
9. **Leaving: account deletion.**
10. **Support Simian (tips) and information screens.**
11. **The real catalogue: seeding and image pipeline.**
12. **Infrastructure, delivery and operations.**
13. **Store presence and release readiness.**

## Epic 1: Walking skeleton: a guest browses the catalogue

A guest opens the app, sees the category grid, drills into a listing and opens a product, served by the Rust API from PostgreSQL through the contract. This proves every layer (AD-1, AD-2, AD-3, AD-10, AD-11) before features are added.

### Story 1.1: Backend workspace scaffold

```yaml
key: 1-1-backend-scaffold
title: Backend Cargo workspace with health probes, migrations and logging
depends_on: []
touches: [backend/Cargo.toml, backend/rust-toolchain.toml, backend/crates/, backend/migrations/, backend/CLAUDE.md]
sources: []
```

As the developer team, I want the hexagonal Cargo workspace in place, so that every backend story lands in the right crate.

**Acceptance Criteria:**

- AC-1: Given the workspace, when built, then crates `domain`, `store`, `integrations`, `api` and `seed` exist with the AD-2 dependency directions, and a test fails if `domain` depends on another workspace crate or `api` on `seed`.
- AC-2: `GET /healthz` returns 200; `GET /readyz` returns 200 only when the database answers (AD-17).
- AC-3: Pending sqlx migrations run at startup under an advisory lock; migrations are forward-only and numbered.
- AC-4: Logs are `tracing` JSON with only the C-9 allowlisted fields; a test fails on any other field (NFR-S3).
- AC-5: Crate versions are the newest stable at scaffold, pinned in `Cargo.lock` and `rust-toolchain.toml`; `backend/CLAUDE.md` records build, lint and test commands.

### Story 1.2: Mobile app scaffold

```yaml
key: 1-2-mobile-scaffold
title: Flutter app with flavors, core layers, Drift store, router and localisation
depends_on: []
touches: [mobile/pubspec.yaml, mobile/.fvmrc, mobile/lib/main.dart, mobile/lib/core/, mobile/config/, mobile/android/, mobile/ios/, mobile/CLAUDE.md]
sources: []
```

As the developer team, I want the Flutter app skeleton with flavors and core services, so that features plug into one structure.

**Acceptance Criteria:**

- AC-1: Flavors `ios`/`android` × `dev`/`staging`/`prod` build (since spec v0.7 only `dev` and `prod` are needed; `staging` is removed by a follow-up), each reading `config/<env>.json` via `--dart-define-from-file`; no environment value is compiled into another (FR-65.AC-1).
- AC-2: `core/` holds api, store (Drift with `catalogue` and `user` scopes, AD-11), config, errors, l10n and `ui/adaptive`; `go_router` owns navigation; Riverpod holds state.
- AC-3: Strings live only in ARB files for English and Spanish, with English fallback; a test fails on a hard-coded user-facing string (NFR-L1).
- AC-4: The four-tab shell (Shop, Basket, Orders, Profile) exists (UX-DR2).
- AC-5: Versions are pinned in `.fvmrc` and `pubspec.lock`; `mobile/CLAUDE.md` records build, analyze and test commands.

### Story 1.3: Catalogue contract

```yaml
key: 1-3-contract-catalogue
title: OpenAPI contract for categories, products and problem errors, with generated Dart client
depends_on: [1-1-backend-scaffold, 1-2-mobile-scaffold]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/, backend/crates/api/tests/]
sources: []
```

As the developer team, I want the catalogue endpoints defined in the contract first, so that server and client agree (NFR-M1).

**Acceptance Criteria:**

- AC-1: `simian.yaml` (OpenAPI 3.0.3) defines public `GET /categories`, `GET /products` (opaque cursor, category, `lang`), `GET /products/{id}`, with money as `*_eur_minor` integers and image R2 paths (AD-3, AD-4, AD-10, FR-18.AC-1).
- AC-2: Errors are `application/problem+json` with the AD-12 `code` enum.
- AC-3: The Dart client is generated with the pinned `openapi-generator` `dart-dio` and is not hand-edited; a test proves nullable and enum fields round-trip.
- AC-4: A route test asserts the YAML path/method set equals the axum router's.

### Story 1.4: Catalogue schema and read API

```yaml
key: 1-4-catalogue-api  # gitleaks:allow (story key, false positive; ADR 0024 exception approved by the owner 2026-12-05)
title: Catalogue tables, translations and keyset-paginated public read endpoints
depends_on: [1-3-contract-catalogue]
touches: [backend/migrations/, backend/crates/domain/, backend/crates/store/src/catalogue/, backend/crates/api/src/catalogue/]
sources: []
```

As a guest, I want categories and products served quickly in my language, so that I can browse.

**Acceptance Criteria:**

- AC-1: Migrations create `categories`, `products`, `product_translations`, `category_translations` and `product_images` owned by `store::catalogue` (AD-2, AD-10).
- AC-2: `GET /categories` returns the 8 top-level categories in `sort_order` with children (FR-11.AC-1, FR-11.AC-2).
- AC-3: `GET /products` pages with an opaque (sort key, id) cursor with no duplicates or gaps (FR-12.AC-1); no offset pagination exists.
- AC-4: Text is localised per field with English fallback (FR-29.AC-4); `rating_average` is `null` when `rating_count` is 0 (C-7).
- AC-5: `GET /products/{id}` returns images in `sort_order` as paths only (FR-13.AC-1, FR-18.AC-1, FR-18.AC-2); unknown id returns 404 `not_found`.
- AC-6: Integration tests validate every response against the contract schema (AD-3).

### Story 1.5: Seed CLI skeleton with fixture catalogue

```yaml
key: 1-5-seed-fixture-catalogue
title: simian-seed binary loading a small deterministic fixture catalogue
depends_on: [1-4-catalogue-api]
touches: [backend/crates/seed/, backend/data/fixtures/]
sources: []
```

As the owner, I want a seed command that loads a small catalogue with no network, so that every environment and test has data.

**Acceptance Criteria:**

- AC-1: `simian-seed seed --fixture` loads 8 categories, subcategories and about 50 products with translations and placeholder image paths from files in the repo; the API has no seeding code path (FR-57.AC-1).
- AC-2: Database settings come from configuration and environment; no secret is in the repo (FR-57.AC-2).
- AC-3: Product ids are UUID v5 from the seed key; two runs give identical rows (FR-58.AC-5).
- AC-4: Re-running creates no duplicates.

### Story 1.6: Mobile browse: home, listing and product detail

```yaml
key: 1-6-mobile-browse
title: Guest home category grid, infinite listing and product detail with cached images
depends_on: [1-3-contract-catalogue, 1-7-brand-theme]
touches: [mobile/lib/features/catalogue/, mobile/lib/features/product/, mobile/lib/core/api/]
sources: []
```

As a guest, I want to browse categories and open products without signing in, so that I can enjoy the catalogue at once.

**Acceptance Criteria:**

- AC-1: A fresh install opens Home with no sign-in prompt (FR-1.AC-1); the grid shows 8 categories with localised names and images (FR-11.AC-1).
- AC-2: Category drill-down and leaf listing follow FR-11.AC-2; the listing scrolls infinitely, ends with "That's everything" and shows skeleton cards while loading (FR-12.AC-1, FR-12.AC-3).
- AC-3: Cards show image, title, display price, discount and rating per FR-12.AC-2 as one accessible element (UX-DR5).
- AC-4: Product detail shows the swipeable carousel with a "3 of 4" label, text, price and rating (FR-13.AC-1, FR-13.AC-2).
- AC-5: Images use thumbnail/detail variants, disk cache, placeholder and fallback, with `alt_text` labels (FR-18.AC-2, FR-19.AC-1–AC-3).
- AC-6: Prices display as EUR from `*_eur_minor` until story 3-3 adds conversion.

### Story 1.7: Brand theme and design tokens

```yaml
key: 1-7-brand-theme
title: One theme in core/ui from DESIGN.md tokens, bundled fonts and contrast test
depends_on: [1-2-mobile-scaffold]
touches: [mobile/lib/core/ui/, mobile/assets/fonts/, mobile/assets/brand/, mobile/test/core/ui/]
sources: []
```

As a user, I want a consistent, readable look in light and dark mode, so that the app feels polished and accessible.

**Acceptance Criteria:**

- AC-1: Colours, typography, spacing, shapes and elevation come from DESIGN.md through one theme in `core/ui` (UX-DR1, FR-64.AC-1).
- AC-2: A test checks every palette text/background pair in both themes against WCAG AA (NFR-A1, SM-6).
- AC-3: Each bundled font's licence permits bundling and is recorded beside it (FR-64.AC-2).
- AC-4: The logo follows the OD-1 decision (default: Safta (UX Designer)'s recommendation).
- AC-5: Adaptive widgets in `core/ui/adaptive` pick Cupertino or Material (AD-11).

## Epic 2: External-system guardrails and kill switches

No code can contact an external system that is not `Approved`, every integration can be switched off without a deploy, and deferred work has one runner (AD-7, AD-15, AD-16, AD-19, AD-21, NFR-S6).

### Story 2.1: Config contract

```yaml
key: 2-1-contract-config
title: OpenAPI contract for public GET /config
depends_on: [1-3-contract-catalogue]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/]
sources: []
```

As the developer team, I want the client flag family in the contract, so that app and API agree on switches.

**Acceptance Criteria:**

- AC-1: Public `GET /config` returns the client key family of AD-15 (`auth.enabled`, `auth.providers.{google,facebook,apple}`, `maps.enabled`, `push.enabled`, `tips.enabled`, `reviews.write_enabled`, `images.enabled`, `integrity.enabled`) and limit keys.
- AC-2: The Dart client is regenerated; the route test passes.

### Story 2.2: Flags table, config endpoint and flags CLI

```yaml
key: 2-2-flags-config
title: flags table reloaded every 60 s, GET /config and simian-seed flags set
depends_on: [2-1-contract-config, 1-5-seed-fixture-catalogue]
touches: [backend/migrations/, backend/crates/store/src/flags/, backend/crates/api/src/config/, backend/crates/seed/src/flags/, contract/client-integrations.yaml]
sources: []
```

As the owner, I want to switch integrations off without a release, so that a failing or unapproved system degrades only its feature (NFR-S6).

**Acceptance Criteria:**

- AC-1: `flags(key, value jsonb)` changes only through `simian-seed flags set`; the API reloads it every 60 s (AD-15).
- AC-2: One `systems.<system>.enabled` key exists per backend `System` variant; a test fails if a variant has none.
- AC-3: `GET /config` returns the client family; a key whose adapter's register rows are not `Approved` is forced `false` (AD-21).
- AC-4: Limit keys can only lower limits.

### Story 2.3: Shared outbound HTTP client

```yaml
key: 2-3-outbound-client
title: OutboundClient enforcing register approval, switch, pinned host, timeouts and backoff
depends_on: [2-2-flags-config]
touches: [backend/crates/integrations/src/http/, backend/crates/integrations/build.rs]
sources: []
```

As the owner, I want every backend call to an external system to pass one gate, so that nothing unapproved is ever contacted (S-1, C-5).

**Acceptance Criteria:**

- AC-1: `build.rs` embeds the `docs/source-register.md` rows; the client refuses a variant whose row is missing or not `Approved`, in every environment (AD-16 step 1).
- AC-2: It refuses a switched-off variant, and checks the URL is `https` on exactly the pinned host (subdomains only for image sources and `r2_upload`); a build test checks each host lies within its row's domain.
- AC-3: Every variant has finite connect and request timeouts; retries use exponential backoff with full jitter (500 ms base, 30 s cap, 4 attempts) for idempotent requests only, honouring `Retry-After`.
- AC-4: No redirects, no proxy, fixed honest `User-Agent`; only C-9 fields are logged.
- AC-5: A lint test fails if any other module constructs an HTTP client; dev-only variants compile only under the `dev-sources` feature.

### Story 2.4: System blocks, holds and owner alerts

```yaml
key: 2-4-system-blocks-holds
title: Per-system holds, throttle events, blocks and simian-seed systems unblock
depends_on: [2-3-outbound-client, 2-5-job-runner]
touches: [backend/migrations/, backend/crates/store/src/systems/, backend/crates/integrations/src/http/, backend/crates/seed/src/systems/, backend/crates/domain/src/alerts.rs]
sources: []
```

As the owner, I want a provider that blocks or keeps throttling us to stop being called and to be told, so that we never work around a block (S-5, AD-19).

**Acceptance Criteria:**

- AC-1: Every 429/503 upserts `system_holds`; holds ≤ 60 s are waited in line, longer return `Throttled { retry_at }` (AD-16).
- AC-2: 403/451, 401 on a credential exchange, or three throttle events in 10 minutes move the system to `system_blocks`; block and hold are read uncached on every call.
- AC-3: The job runner logs `external_system_blocked` once per block and `external_system_throttled` once per long hold; the `alerts` event enum is defined for the alert rules of story 12-5.
- AC-4: Only `simian-seed systems unblock <system>` clears a block; a seed run that hits `Blocked`, `NotApproved` or `Throttled` exits with code 3 naming the system.

### Story 2.5: Job runner

```yaml
key: 2-5-job-runner
title: In-process PostgreSQL jobs runner with per-kind semantics and reaper
depends_on: [1-1-backend-scaffold]
touches: [backend/migrations/, backend/crates/domain/src/jobs/, backend/crates/store/src/jobs/, backend/crates/api/src/jobs/]
sources: []
```

As the developer team, I want one runner for deferred work, so that notifications and deletions retry correctly without a second scheduler (AD-7).

**Acceptance Criteria:**

- AC-1: `jobs(kind, run_at, payload, attempts, state, claimed_at, user_id NULL)` with `ON DELETE CASCADE`; the runner polls every 30 s with `FOR UPDATE SKIP LOCKED` and claims before calling.
- AC-2: `domain::jobs::semantics(kind)` declares at-most-once or at-least-once; the runner and reaper read only it.
- AC-3: At-most-once jobs fail permanently; at-least-once jobs retry with jittered backoff capped at 1 h, no attempt cap; switched-off, held or blocked systems return the job to `pending` without spending an attempt.
- AC-4: The reaper handles jobs `sending` for over 10 minutes per their semantics and logs `job_stuck`; it prunes throttle events older than 24 h.

### Story 2.6: Mobile integration gate

```yaml
key: 2-6-mobile-integration-gate
title: IntegrationGate from generated approvals and cached /config, no SDK self-start
depends_on: [2-2-flags-config, 1-2-mobile-scaffold]
touches: [mobile/tool/gen_approvals.dart, mobile/lib/core/integrations/, mobile/lib/core/config/, mobile/android/app/src/main/AndroidManifest.xml, mobile/ios/Runner/Info.plist]
sources: []
```

As the owner, I want the app's provider SDKs gated on approval and switches, so that no SDK contacts a system that is not approved (AD-21).

**Acceptance Criteria:**

- AC-1: `gen_approvals.dart` generates the committed `approvals.g.dart` from the register; a test fails when it is stale.
- AC-2: `IntegrationGate.enabled(adapter)` is true only when every named row is `Approved` and the key (or compiled default) is on; a test fails when a compiled default is `true` for an unapproved adapter.
- AC-3: `/config` is cached in the `catalogue` scope for 5 minutes; with no cache the flavor defaults apply.
- AC-4: `FirebaseInitProvider` is removed, Messaging auto-init is off, Facebook auto-init, app events and advertiser ID are `false`; a build test checks each flavor's merged manifest and `Info.plist` (NFR-P6).

## Epic 3: Shopping as a guest: search, currency, language, offline and polish

A guest searches, filters and sorts in their language and currency, keeps browsing offline, and never meets a raw error or a dead end.

### Story 3.1: Search, filter, sort and currencies contract

```yaml
key: 3-1-contract-search
title: Contract for search, filters, sort orders and GET /currencies
depends_on: [1-3-contract-catalogue]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/, backend/openapi/currency-vectors.json]
sources: []
```

As the developer team, I want search, filter, sort and rates in the contract, so that both sides implement the same parameters.

**Acceptance Criteria:**

- AC-1: `GET /products` accepts `q`, `category`, `min_price_minor`/`max_price_minor` with `currency`, `min_rating` and `sort` (`price_asc`, `price_desc`, `rating`, `newest`).
- AC-2: Public `GET /currencies` returns EUR, USD and GBP with integer `rate_ppm` and minor-unit digits (AD-4, FR-30.AC-4).
- AC-3: `currency-vectors.json` holds the shared conversion test vectors; the client is regenerated.

### Story 3.2: Search, filters and sort on the API

```yaml
key: 3-2-search-api
title: PostgreSQL full-text search, filters and stable sorts across pages
depends_on: [3-1-contract-search, 3-3-currency-service, 1-4-catalogue-api]
touches: [backend/migrations/, backend/crates/store/src/catalogue/, backend/crates/api/src/catalogue/]
sources: []
```

As a guest, I want to find products by words and narrow them, so that I reach what I want quickly.

**Acceptance Criteria:**

- AC-1: Generated `tsvector` columns per language config with GIN indexes; a word in title or description finds the product (FR-14.AC-1, AD-10).
- AC-2: Price filters convert display bounds to EUR with the widening inverse rule and re-filter on display price (FR-15.AC-1, AD-4); rating and category (with descendants) filters hold (FR-15.AC-2, FR-15.AC-3).
- AC-3: Each sort is correct across page boundaries with `id` as the tie-break (FR-16.AC-1).
- AC-4: Search over 5,000 products answers p95 ≤ 500 ms in a benchmark test (NFR-PF3).

### Story 3.3: Currency service on both sides

```yaml
key: 3-3-currency-service
title: domain::currency and core/currency with shared vectors and rate-use lint tests
depends_on: [3-1-contract-search]
touches: [backend/crates/domain/src/currency/, backend/crates/api/src/currencies/, mobile/lib/core/currency/]
sources: []
```

As a user, I want prices in my currency that match what the server charges, so that checkout never surprises me.

**Acceptance Criteria:**

- AC-1: Rust and Dart implement the AD-4 per-unit rule with hardcoded phase-1 rates and pass every vector in `currency-vectors.json` (FR-31.AC-2).
- AC-2: A lint test on each side fails if any other module multiplies by a rate (FR-31.AC-1).
- AC-3: `GET /currencies` serves the rates; the interface lets a live source replace the constants without changing callers (FR-31.AC-3, NFR-M2).
- AC-4: Rounding is to the minor unit with no re-applied charm endings (FR-30.AC-5).

### Story 3.4: Mobile search, filters and sort

```yaml
key: 3-4-mobile-search-filter
title: Search screen, filter and sort sheet, active-filter chips
depends_on: [3-2-search-api, 1-6-mobile-browse]
touches: [mobile/lib/features/search/, mobile/lib/features/catalogue/]
sources: []
```

As a guest, I want to search and filter in the app, so that I find a lamp rated 4 stars and up.

**Acceptance Criteria:**

- AC-1: The Home search field opens search with on-device recent queries; results use the listing pattern with filters and sort (FR-14.AC-2, UX-DR7).
- AC-2: The filter sheet holds the category tree, price range in the active currency, rating chips, "Show N results" and "Clear all" (FR-15.AC-4).
- AC-3: Active filters show as removable chips; no results shows the search empty state (FR-14.AC-3).

### Story 3.5: Language and currency preferences

```yaml
key: 3-5-language-currency-prefs
title: Device-locale defaults, guest overrides and live repricing
depends_on: [3-3-currency-service, 1-6-mobile-browse]
touches: [mobile/lib/features/settings/, mobile/lib/core/l10n/, mobile/lib/core/currency/, mobile/lib/l10n/]
sources: []
```

As a guest, I want the app in my language and currency, so that prices and text make sense to me.

**Acceptance Criteria:**

- AC-1: First launch uses the device language if supported, else English (FR-29.AC-1, FR-29.AC-2); the Spanish ARB file is complete (FR-29.AC-5).
- AC-2: Default currency follows the device region (ES → EUR, US → USD, unmapped → USD) (FR-30.AC-1).
- AC-3: Guest overrides are stored in the `catalogue` scope; a change applies at once and reprices every visible price without restart (FR-29.AC-3, FR-30.AC-2).

### Story 3.6: Offline cache and banner

```yaml
key: 3-6-offline-cache
title: Cache-then-network repositories with TTL, pull to refresh and offline banner
depends_on: [1-6-mobile-browse]
touches: [mobile/lib/core/store/, mobile/lib/core/connectivity/, mobile/lib/features/catalogue/data/]
sources: []
```

As a guest on a flight, I want to keep browsing what I saw, so that the app stays useful with no signal.

**Acceptance Criteria:**

- AC-1: Catalogue repositories emit cache, fetch, upsert; cached data shows at once (FR-40.AC-1).
- AC-2: Entries expire after 24 h and still show offline (FR-40.AC-2); pull to refresh forces a fetch (FR-40.AC-3).
- AC-3: A persistent offline banner appears and disappears with connectivity (FR-41.AC-1); network-only actions say they need a connection (FR-41.AC-2).
- AC-4: A warm-cache cold start reaches an interactive Home in ≤ 2 s on the reference device (NFR-PF2).

### Story 3.7: Error mapping, empty states and loading states

```yaml
key: 3-7-errors-empty-states
title: core/errors mapper, inline error panels, mascot empty states and skeletons
depends_on: [1-6-mobile-browse]
touches: [mobile/lib/core/errors/, mobile/lib/core/ui/states/, mobile/assets/mascot/]
sources: []
```

As a user, I want every problem explained with a way forward, so that I am never stuck.

**Acceptance Criteria:**

- AC-1: One mapper turns each AD-12 `code` plus `offline`/`unreachable` into ARB copy; unknown codes map to the generic retry message (FR-42.AC-4).
- AC-2: Distinct copy exists for no internet, backend unreachable, backend error and store purchase failed (FR-42.AC-1), each with retry or another way forward (FR-42.AC-2, NFR-R1), shown inline (FR-42.AC-3).
- AC-3: The seven §13 empty states exist with mascot, copy and action (FR-43.AC-1); skeleton shimmer turns off under Reduce Motion (FR-42.AC-6, UX-DR14).

### Story 3.8: Adaptive tablet and landscape layout

```yaml
key: 3-8-adaptive-layout
title: Breakpoints, tablet master-detail, rail navigation and safe areas
depends_on: [1-6-mobile-browse]
touches: [mobile/lib/core/ui/adaptive/, mobile/lib/features/catalogue/ui/, mobile/lib/features/product/ui/]
sources: []
```

As a tablet user, I want the space used well, so that I can browse and read details side by side.

**Acceptance Criteria:**

- AC-1: Grids show 2 columns on phones and 4–5 on tablets (FR-45.AC-1).
- AC-2: Shop uses listing | detail master–detail on medium-landscape and expanded widths, with a navigation rail (FR-45.AC-2, UX-DR2, UX-DR3).
- AC-3: Portrait and landscape work on phones and tablets with no lost content (FR-45.AC-3); nothing sits behind notches or system bars (FR-45.AC-4).
- AC-4: Every screen stays usable at 200% text (NFR-A2).

## Epic 4: Accounts: sign in only when needed

A guest is asked to sign in only for gated actions, signs in with Apple, Google or Facebook, and lands back where they were with the action done.

### Story 4.1: Identity contract

```yaml
key: 4-1-contract-identity
title: Contract for /me and auth problem codes
depends_on: [1-3-contract-catalogue]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/]
sources: []
```

As the developer team, I want the identity endpoints in the contract, so that sign-in work on both sides agrees.

**Acceptance Criteria:**

- AC-1: `GET /me`, `PATCH /me` (language, currency, notifications) and `DELETE /me` (no body) are defined with bearer and `X-Firebase-AppCheck` security schemes. There is no Apple endpoint (AD-20).
- AC-2: 401 responses distinguish `unauthenticated` and `integrity_required`; 429 carries `Retry-After`.

### Story 4.2: Token validation and lazy provisioning

```yaml
key: 4-2-auth-extractor
title: AuthUser extractor with JWKS, deletion-marker check and single-row provisioning
depends_on: [4-1-contract-identity, 2-3-outbound-client]
touches: [backend/migrations/, backend/crates/api/src/auth/, backend/crates/domain/src/account/, backend/crates/store/src/users/, backend/crates/integrations/src/firebase/]
sources: [googleapis.com]
```

As a signed-in user, I want the API to know me from my Firebase token, so that my account exists without a registration form.

**Acceptance Criteria:**

- AC-1: Tokens are verified per FR-8.AC-1 against cached JWKS honouring `Cache-Control`; rotation causes no 401 for valid tokens (FR-8.AC-3).
- AC-2: Bad signature, issuer, audience, expiry, future `iat` or a matching deletion marker return 401 and store nothing (FR-8.AC-2).
- AC-3: Inside one transaction holding `pg_advisory_xact_lock` on the marker, the extractor inserts the user `ON CONFLICT DO NOTHING`; concurrent first calls leave one row (FR-5.AC-1, FR-5.AC-2, AD-5).
- AC-4: The user row holds only NFR-P1 data (FR-5.AC-3); `GET /me` and `PATCH /me` work; every user-scoped query has a `user_id` predicate (NFR-S4).
- AC-5: Non-public endpoints without a valid token return 401 (FR-2.AC-3); public ones need none (FR-8.AC-4); tokens never reach logs (FR-8.AC-5).

### Story 4.3: App Check verification layer

```yaml
key: 4-3-appcheck-layer
title: Server verification of X-Firebase-AppCheck on non-public routes
depends_on: [4-2-auth-extractor, 2-2-flags-config]
touches: [backend/crates/api/src/integrity/, backend/crates/integrations/src/appcheck/]
sources: [firebaseappcheck.googleapis.com]
```

As the owner, I want only genuine app builds to reach authenticated endpoints, so that abuse is harder (FR-54).

**Acceptance Criteria:**

- AC-1: The layer verifies RS256, `iss`, `aud` containing `projects/<project_number>` and `sub` in the app-id list, per environment (AD-13).
- AC-2: With `integrity.enabled` on, missing or invalid tokens on non-public routes return 401 `integrity_required` (FR-54.AC-2); public reads are never gated.
- AC-3: With the flag off, the layer does not enforce.

### Story 4.4: Per-user rate limits

```yaml
key: 4-4-user-rate-limits
title: In-process token buckets per user with 429 rate_limited
depends_on: [4-2-auth-extractor]
touches: [backend/crates/api/src/ratelimit/]
sources: []
```

As the owner, I want authenticated calls limited per user, so that one account cannot overload the API (FR-55).

**Acceptance Criteria:**

- AC-1: Authenticated routes allow 120 requests/min with burst 30; `POST /orders` and `POST …/reviews` 10/min (AD-14), from config that can only lower them.
- AC-2: Exceeding returns 429 `rate_limited` with `Retry-After` (FR-55.AC-1, FR-55.AC-2).

### Story 4.5: UserSession, account sheet and gated actions

```yaml
key: 4-5-account-sheet
title: UserSession with Google sign-in, the account sheet and resume of the gated action
depends_on: [4-2-auth-extractor, 2-6-mobile-integration-gate, 3-7-errors-empty-states]
touches: [mobile/lib/core/auth/, mobile/lib/features/onboarding_prompt/, mobile/lib/core/integrations/auth/, mobile/lib/core/integrations/auth_google/, mobile/lib/core/integrations/firebase_core/]
sources: [identitytoolkit.googleapis.com, securetoken.googleapis.com, accounts.google.com]
```

As a guest, I want to be asked to sign in only when I try a gated action and then have it done, so that sign-up never gets in my way (UJ-1).

**Acceptance Criteria:**

- AC-1: Each FR-2 action opens the account sheet and does not run (FR-2.AC-1); nothing else opens it (FR-2.AC-2, CM-3).
- AC-2: The sheet shows the action's reason line, the enabled providers and the "same step" footer; dismissing changes nothing (FR-3.AC-1–AC-3, UX-DR6).
- AC-3: Google sign-in through Firebase Auth works; failure shows an inline message, cancel shows none (FR-4.AC-3); a disabled or unapproved provider is absent (FR-4.AC-4, FR-4.AC-5).
- AC-4: After success the pending action completes on the same screen (FR-6.AC-1, FR-6.AC-2); guest basket/orders empty states' "Create an account" lands on that tab (FR-44.AC-1).
- AC-5: On iOS Google appears only when Sign in with Apple is also enabled (FR-4.AC-1, FR-4.AC-4).
- AC-6: Only `UserSession` signs in; the Firebase ID token is sent as `Authorization: Bearer`; a persisting 401 `unauthenticated` after one forced refresh clears the user scope (AD-11).

### Story 4.6: Facebook sign-in

```yaml
key: 4-6-facebook-sign-in
title: Facebook Login adapter with minimal SDK data
depends_on: [4-5-account-sheet]
touches: [mobile/lib/core/integrations/auth_facebook/, mobile/android/app/src/main/AndroidManifest.xml, mobile/ios/Runner/Info.plist]
sources: [facebook.com, graph.facebook.com]
```

As a guest, I want to sign in with Facebook, so that I use the account I already have.

**Acceptance Criteria:**

- AC-1: Facebook sign-in through Firebase Auth works from the account sheet on both platforms (FR-4.AC-1, FR-4.AC-2).
- AC-2: The SDK is initialised only by `auth_facebook`, with automatic app events and advertiser-ID collection off (NFR-P6, AD-21).
- AC-3: `auth.providers.facebook` off removes it from the sheet without affecting other users (FR-4.AC-5).

### Story 4.7: Sign in with Apple on iOS

```yaml
key: 4-7-apple-sign-in
title: Native Sign in with Apple on iOS through Firebase
depends_on: [4-5-account-sheet, 4-1-contract-identity]
touches: [mobile/lib/core/integrations/auth_apple/, mobile/ios/]
sources: [appleid.apple.com]
```

As a guest on an iPhone, I want to sign in with Apple, so that I can create an account without sharing more than I choose.

**Acceptance Criteria:**

- AC-1: On iOS the sheet offers Sign in with Apple through the native flow; the app signs in to Firebase with the Apple credential and nonce, and Firebase issues the ID token (AD-20, FR-4.AC-1).
- AC-2: On Android the sheet shows no Apple button, and the Android build contains no Apple sign-in code path (FR-4.AC-2).
- AC-3: The backend has no Apple endpoint and stores no Apple token or code; Apple codes and tokens never reach logs (NFR-S3).

### Story 4.8: Sign out and preference carry-over

```yaml
key: 4-8-sign-out-prefs
title: Sign out to guest mode, and device preferences copied to new profiles
depends_on: [4-5-account-sheet, 3-5-language-currency-prefs]
touches: [mobile/lib/core/auth/, mobile/lib/features/profile/, backend/crates/domain/src/account/]
sources: []
```

As a user, I want sign-out to leave a clean guest app and my language and currency to follow me, so that devices behave predictably.

**Acceptance Criteria:**

- AC-1: Sign-out asks for confirmation, then clears the `user` scope and shows guest empty states; the catalogue stays browsable offline (FR-9.AC-1, FR-9.AC-2).
- AC-2: Sign-out first unregisters the push token best effort (FR-9.AC-3; endpoint from story 7-1, a no-op until it exists).
- AC-3: A new account gets the guest's language and currency (FR-7.AC-1); a returning user's profile values win on a new device (FR-7.AC-2, FR-29.AC-3).

### Story 4.9: Client app integrity

```yaml
key: 4-9-mobile-app-check
title: Firebase App Check on the client with App Attest and Play Integrity
depends_on: [4-3-appcheck-layer, 2-6-mobile-integration-gate]
touches: [mobile/lib/core/integrations/integrity/, mobile/lib/core/api/]
sources: [firebaseappcheck.googleapis.com]
```

As the owner, I want the app to attest once per session, so that authenticated calls carry an integrity token without slowing the user.

**Acceptance Criteria:**

- AC-1: The check runs once per session and the token is sent as `X-Firebase-AppCheck` on non-public calls (FR-54.AC-1).
- AC-2: On 401 `integrity_required` the app refreshes the token and retries once, clearing nothing (FR-54.AC-3, AD-11).
- AC-3: The debug provider exists only in `dev` builds; a test checks prod builds exclude it (FR-54.AC-5, FR-65.AC-2).
- AC-4: A device that cannot attest still browses as a guest (FR-54.AC-2).

## Epic 5: Basket and pretend checkout

A signed-in user fills a basket, picks an address and a play card, and places a pretend order that the server prices and stores once.

### Story 5.1: Orders and addresses contract

```yaml
key: 5-1-contract-orders
title: Contract for addresses CRUD, POST/GET orders and checkout problem codes
depends_on: [4-1-contract-identity]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/]
sources: []
```

As the developer team, I want checkout endpoints in the contract first, so that cart, checkout and orders agree.

**Acceptance Criteria:**

- AC-1: `GET/POST /me/addresses`, `PATCH/DELETE /me/addresses/{id}` with `geocode_no_match`.
- AC-2: `POST /orders` with `Idempotency-Key`, `currency`, `displayed_total_minor`, `play_card_id`, `address_id`, lines; 200 replay, 409 `price_changed` with new lines, 402 `card_declined` (AD-9).
- AC-3: `GET /orders` (cursor, newest first) and `GET /orders/{id}` with origin, destination, the four timestamps and line snapshots (FR-27.AC-1).

### Story 5.2: Local basket

```yaml
key: 5-2-cart
title: Local-only basket with quantity stepper and live subtotal
depends_on: [4-5-account-sheet, 3-3-currency-service]
touches: [mobile/lib/features/cart/, mobile/lib/features/product/ui/]
sources: []
```

As a user, I want to add products and change quantities instantly, even offline, so that filling a basket is fun.

**Acceptance Criteria:**

- AC-1: "Add to basket" on product detail adds or increments with the snackbar and haptic; at 10 the button reads "Max 10 in basket" (FR-20.AC-1, FR-20.AC-4, UX-DR5).
- AC-2: The stepper turns into a trash "Remove" at 1; the subtotal in the active currency updates at once and is announced (FR-20.AC-2, UX-DR8).
- AC-3: The basket lives in the `user` scope, works offline, survives restart and is not synced (FR-20.AC-3, FR-20.AC-5).

### Story 5.3: Addresses API with geocoding

```yaml
key: 5-3-addresses-api
title: Address CRUD with one default and one geocode per save
depends_on: [5-1-contract-orders, 4-2-auth-extractor, 2-4-system-blocks-holds]
touches: [backend/migrations/, backend/crates/store/src/addresses/, backend/crates/api/src/addresses/, backend/crates/integrations/src/geocoding/]
sources: [maps.googleapis.com]
```

As a user, I want to save delivery addresses, so that my parcel knows where to go.

**Acceptance Criteria:**

- AC-1: Create, edit and delete work, ownership-checked (404 when not owned); exactly one default when any exist (FR-33.AC-1, NFR-S4).
- AC-2: Create and edit geocode once and store coordinates; listing and ordering never geocode (FR-33.AC-2, NFR-C2).
- AC-3: No match returns 422 `geocode_no_match` and saves nothing (FR-33.AC-3); a switched-off or throttled geocoder returns 503 `unavailable`.

### Story 5.4: Mobile addresses

```yaml
key: 5-4-mobile-addresses
title: Address list, form and picker sheet
depends_on: [5-3-addresses-api, 3-7-errors-empty-states]
touches: [mobile/lib/features/address/]
sources: []
```

As a user, I want to manage addresses in Profile and checkout, so that I can deliver to home or work.

**Acceptance Criteria:**

- AC-1: The form has the UX-DR13 fields; a no-match shows the inline message under street (FR-33.AC-3).
- AC-2: Delete by swipe or overflow; deleting the default makes the next one default; the empty state shows when none (FR-43.AC-1).
- AC-3: Address save is online only and never queued (AD-11).

### Story 5.5: Order creation API

```yaml
key: 5-5-orders-api
title: Idempotent, server-priced POST /orders with delivery plan, snapshots and play cards
depends_on: [5-1-contract-orders, 5-3-addresses-api, 3-3-currency-service, 2-5-job-runner]
touches: [backend/migrations/, backend/crates/domain/src/orders/, backend/crates/domain/src/delivery/, backend/crates/store/src/orders/, backend/crates/api/src/orders/]
sources: []
```

As a user, I want my pretend order stored exactly once at the price I confirmed, so that tracking and history are right.

**Acceptance Criteria:**

- AC-1: `UNIQUE(user_id, idempotency_key)`; a replay returns the original order (FR-21.AC-5, AD-9).
- AC-2: Lines are priced from the catalogue and converted through `domain::currency`; a total ≠ `displayed_total_minor` returns 409 `price_changed` and creates nothing (FR-21.AC-7, FR-21.AC-8).
- AC-3: Play card `decline` returns 402 `card_declined` and creates nothing; only `play_card_id` is stored (FR-22.AC-2, FR-22.AC-4).
- AC-4: `domain::delivery::plan` sets the four timestamps once, ordered and 2–5 days out, and the warehouse from the order id (FR-25.AC-1–AC-4, FR-24.AC-5).
- AC-5: The order stores currency, rate, per-line EUR and display prices, total, title/image snapshots and address text/coordinates (FR-24.AC-1–AC-4, FR-33.AC-4); `GET /orders` and `GET /orders/{id}` return them, 404 for another user's order (FR-28.AC-4).
- AC-6: Order numbers render as `SIM-` + 8 Crockford base32 chars.

### Story 5.6: Mobile checkout and confirmation

```yaml
key: 5-6-mobile-checkout
title: Single-screen pretend checkout, play cards and confirmation
depends_on: [5-5-orders-api, 5-2-cart, 5-4-mobile-addresses]
touches: [mobile/lib/features/checkout/, mobile/assets/play_cards/]
sources: []
```

As a user, I want to place a pretend order with a toy card and see it confirmed, so that I finish the core loop (UJ-1).

**Acceptance Criteria:**

- AC-1: Checkout shows lines, total, default address (or "Add address") and four hardcoded play cards with Rotten Banana last; there is no card-number, expiry or CVC field anywhere (FR-21.AC-1, FR-22.AC-1, UX-DR9).
- AC-2: "Place pretend order" is disabled with hints until address and card are chosen, shows an in-button spinner and ignores repeat taps (FR-21.AC-2).
- AC-3: Every checkout surface shows "Pretend payment — no real money moves." (FR-21.AC-6, FR-64.AC-3); play cards share no visual element with the tip sheet (FR-22.AC-3).
- AC-4: `price_changed` updates basket lines and asks to confirm again; `card_declined` shows the friendly inline message (FR-21.AC-8, FR-22.AC-2).
- AC-5: Offline, checkout cannot open or confirm and says so (FR-21.AC-4).
- AC-6: Success clears the basket and shows order number, delivery window and "No real money moved" (FR-23.AC-1, FR-20.AC-5).

## Epic 6: Orders and delivery tracking

A user watches the parcel move on a map, online or offline, with stage derived from the stored timestamps.

### Story 6.1: Delivery stage and position functions

```yaml
key: 6-1-delivery-functions
title: Pure stage_at, position_at and delivery-window functions in core/delivery
depends_on: [1-2-mobile-scaffold]
touches: [mobile/lib/core/delivery/, mobile/test/core/delivery/]
sources: []
```

As a user, I want the stage and parcel position computed on my device, so that tracking works without the server.

**Acceptance Criteria:**

- AC-1: `stage_at(timestamps, now)` returns each FR-26.AC-1 stage, unit-tested at every boundary (FR-26.AC-2).
- AC-2: `position_at` interpolates in a straight line by elapsed fraction between `shipped_at` and `delivered_at`, at origin before shipping, clamped to [0, 1] (FR-27.AC-2, AD-8).
- AC-3: The window formats `out_for_delivery_at`–`delivered_at` in the device time zone (FR-26.AC-4).

### Story 6.2: Order list and detail

```yaml
key: 6-2-mobile-orders
title: Orders tab list and detail with live stage tracker and offline last-known state
depends_on: [6-1-delivery-functions, 5-5-orders-api, 3-6-offline-cache]
touches: [mobile/lib/features/order/]
sources: []
```

As a user, I want to see my orders and their stage, so that I know where each parcel is (UJ-2).

**Acceptance Criteria:**

- AC-1: The list shows number, date, stored total and current stage, newest first (FR-28.AC-1); detail shows lines, totals, address snapshot and stage (FR-28.AC-2).
- AC-2: An open detail updates its stage when a boundary passes, with an announcement (FR-26.AC-3, UX-DR11).
- AC-3: The last fetched list and details show offline with "Last updated …" (FR-28.AC-3); pull to refresh works (FR-40.AC-3).
- AC-4: Tablet uses list | detail master–detail (UX-DR3); the guest and no-orders empty states show (FR-43.AC-1).

### Story 6.3: Map tracking

```yaml
key: 6-3-map-tracking
title: Google Map with route line, animated parcel marker and text fallback
depends_on: [6-2-mobile-orders, 2-6-mobile-integration-gate]
touches: [mobile/lib/features/order/ui/map/, mobile/lib/core/integrations/maps/]
sources: [maps.googleapis.com]
```

As a user, I want to watch the parcel cross the map, so that the pretend delivery feels real.

**Acceptance Criteria:**

- AC-1: The map auto-fits origin and destination, draws the polyline and animates the marker from `position_at` (1 s on open, then continuous; jump under Reduce Motion) (FR-27.AC-3, UX-DR11).
- AC-2: A text equivalent ("About 60% of the way from …") is always visible; the map is one labelled element, not a focus trap (UX-DR17).
- AC-3: Offline, SDK error or `maps.enabled` off shows stage and window as text with "Retry map" (FR-27.AC-4, NFR-S6).

## Epic 7: Delivery notifications

A user who opts in after their first order gets one notification per stage and lands on the order when tapping it.

### Story 7.1: Devices contract

```yaml
key: 7-1-contract-devices
title: Contract for POST /me/devices and /me/devices/unregister
depends_on: [4-1-contract-identity]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/]
sources: []
```

As the developer team, I want device registration in the contract, so that push work on both sides agrees.

**Acceptance Criteria:**

- AC-1: `POST /me/devices` and `POST /me/devices/unregister` take the token in the JSON body, never the URL (AD-11).

### Story 7.2: Devices and stage notification jobs

```yaml
key: 7-2-push-backend
title: Device tokens, push_stage jobs at order creation and the FCM sender
depends_on: [7-1-contract-devices, 5-5-orders-api, 2-5-job-runner, 2-4-system-blocks-holds]
touches: [backend/migrations/, backend/crates/store/src/devices/, backend/crates/api/src/devices/, backend/crates/integrations/src/fcm/, backend/crates/domain/src/orders/]
sources: [fcm.googleapis.com, oauth2.googleapis.com]
```

As a user with notifications on, I want a push at shipped, out for delivery and delivered, so that I follow the parcel without opening the app.

**Acceptance Criteria:**

- AC-1: `devices.token` is unique; registering an existing token reassigns it to the caller; unregister removes it (FR-36.AC-1, AD-18, FR-9.AC-3).
- AC-2: `POST /orders` writes three `push_stage` jobs at the stage timestamps in the same transaction; each is at most once and never sent twice (FR-37.AC-1, FR-37.AC-2, AD-7).
- AC-3: The sender reads the preference and devices at send time; notifications off sends nothing (FR-35.AC-1); copy follows EXPERIENCE.md, localised.
- AC-4: A job runs within 15 minutes of its timestamp under normal load (FR-37.AC-1).

### Story 7.3: Mobile push opt-in, registration and deep link

```yaml
key: 7-3-mobile-push
title: Contextual permission after first order, token registration and notification deep link
depends_on: [7-2-push-backend, 6-2-mobile-orders, 5-6-mobile-checkout, 2-6-mobile-integration-gate]
touches: [mobile/lib/core/push/, mobile/lib/core/integrations/push/, mobile/lib/features/checkout/ui/]
sources: [fcm.googleapis.com]
```

As a user, I want to be asked about notifications only after my first order, and to land on the order when I tap one.

**Acceptance Criteria:**

- AC-1: Launch never shows the OS permission dialog (FR-39.AC-1); after the first order and tip sheet, the one-line opt-in appears, then the OS dialog; declining stops further prompts (FR-39.AC-2).
- AC-2: After permission the token is registered and re-registered on refresh; guests register nothing (FR-36.AC-1, FR-36.AC-2).
- AC-3: Taps from cold start, background or foreground open the order detail via `core/push` → `go_router`; signed-out or not-owned opens Home silently (FR-38.AC-1, FR-38.AC-2).

## Epic 8: Profile, wishlist and reviews

A user sees their profile, saves favourites and reviews products; the owner can moderate reviews.

### Story 8.1: Wishlist and reviews contract

```yaml
key: 8-1-contract-wishlist-reviews
title: Contract for wishlist, reviews list, submit, report
depends_on: [4-1-contract-identity]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/]
sources: []
```

As the developer team, I want wishlist and review endpoints in the contract first.

**Acceptance Criteria:**

- AC-1: `GET/PUT/DELETE /me/wishlist/{product_id}` and `GET /me/wishlist`.
- AC-2: Public `GET /products/{id}/reviews` (cursor, newest first) with `reviewer_label` and `reviewer_key`, never a user id; `PUT /products/{id}/reviews/mine`; `POST /reviews/{id}/report`.

### Story 8.2: Wishlist API

```yaml
key: 8-2-wishlist-api
title: Wishlist storage with one entry per product
depends_on: [8-1-contract-wishlist-reviews, 4-2-auth-extractor]
touches: [backend/migrations/, backend/crates/store/src/wishlist/, backend/crates/api/src/wishlist/]
sources: []
```

As a user, I want saved products kept on my account, so that I can come back to them.

**Acceptance Criteria:**

- AC-1: Save, remove and list work per user; saving twice keeps one entry (FR-34.AC-1, FR-34.AC-2, NFR-S4).

### Story 8.3: Mobile profile and wishlist

```yaml
key: 8-3-mobile-profile-wishlist
title: Profile header, wishlist screen and notifications toggle
depends_on: [8-2-wishlist-api, 4-8-sign-out-prefs]
touches: [mobile/lib/features/profile/, mobile/lib/features/wishlist/, mobile/lib/features/product/ui/]
sources: []
```

As a user, I want my profile, favourites and notification switch in one tab.

**Acceptance Criteria:**

- AC-1: Profile shows the provider name and avatar, or the mascot placeholder (FR-32.AC-1); guests see only settings rows with "Sign in" (UX-DR2).
- AC-2: The heart on product detail saves and removes (gated for guests); the wishlist opens detail; the empty state shows (FR-34.AC-1, FR-43.AC-1).
- AC-3: The notifications toggle stores the preference on the profile (FR-35.AC-2).

### Story 8.4: Reviews API

```yaml
key: 8-4-reviews-api
title: Review submit/edit with validation, word filter, reports and single rating writer
depends_on: [8-1-contract-wishlist-reviews, 4-2-auth-extractor]
touches: [backend/migrations/, backend/crates/domain/src/reviews/, backend/crates/store/src/reviews/, backend/crates/api/src/reviews/, backend/data/objectionable-words/]
sources: []
```

As a user, I want to rate and review a product, so that others hear what I think.

**Acceptance Criteria:**

- AC-1: Tables `reviews`, `review_reports`, `review_blocks` per AD-18; the list is public, paginated, newest first with "Ana P." or "Simian shopper" labels (FR-17.AC-1).
- AC-2: Submit validates rating 1–5 and comment ≤ 1,000 chars and checks the per-language word list, returning `validation_failed` with nothing stored (FR-17.AC-3, FR-17.AC-7); a second submit edits (FR-17.AC-4).
- AC-3: `store::reviews::recompute_rating` is the only writer of rating fields and counts visible reviews by non-blocked users (FR-17.AC-2).
- AC-4: Report records a row; the review stays visible (FR-17.AC-5); `reviews.write_enabled` off returns 503 `unavailable`.

### Story 8.5: Mobile reviews

```yaml
key: 8-5-mobile-reviews
title: Review list, composer, report and hide-reviewer on device
depends_on: [8-4-reviews-api, 4-5-account-sheet]
touches: [mobile/lib/features/review/, mobile/lib/features/product/ui/]
sources: []
```

As a user, I want to read, write, report and hide reviews comfortably.

**Acceptance Criteria:**

- AC-1: Product detail shows the first page with "load more" (FR-13.AC-2); seeded and user reviews look the same (FR-17.AC-6).
- AC-2: The composer has labelled star buttons, a counter and inline validation, pre-filled "Update review" when one exists (UX-DR12).
- AC-3: Report needs an account and confirms by snackbar; "Hide reviews from this person" works for guests, has Undo and persists in the `catalogue` scope (FR-17.AC-9).

### Story 8.6: Review moderation CLI

```yaml
key: 8-6-review-moderation-cli
title: simian-seed reviews list-reported, remove and block
depends_on: [8-4-reviews-api]
touches: [backend/crates/seed/src/reviews/]
sources: []
```

As the owner, I want to handle reported reviews from the CLI, so that abusive content goes away (App Store 1.2).

**Acceptance Criteria:**

- AC-1: `reviews list-reported` lists newest report first with report counts (FR-17.AC-8).
- AC-2: `reviews remove <id>` hides the review and recomputes the rating (FR-17.AC-5); `reviews block <user>` hides their reviews and stops new ones (FR-17.AC-8).

## Epic 9: Leaving: account deletion

A user deletes their account from the app and all their data is erased at once, with third-party cleanup retried until it succeeds.

### Story 9.1: Account deletion API

```yaml
key: 9-1-delete-account-api
title: DELETE /me transaction, deletion marker and Firebase deletion jobs
depends_on: [4-2-auth-extractor, 2-5-job-runner, 2-4-system-blocks-holds, 5-5-orders-api, 8-4-reviews-api, 8-2-wishlist-api, 7-2-push-backend]
touches: [backend/migrations/, backend/crates/domain/src/account/, backend/crates/store/src/users/, backend/crates/api/src/account/, backend/crates/integrations/src/firebase/]
sources: [identitytoolkit.googleapis.com, oauth2.googleapis.com]
```

As a user, I want deleting my account to erase everything about me, so that I can leave cleanly (UJ-4).

**Acceptance Criteria:**

- AC-1: One transaction under the marker's advisory lock deletes all user rows by cascade, recomputes affected ratings, inserts the HMAC marker and a `firebase_delete_user` job without `user_id` (FR-10.AC-2, FR-10.AC-9, AD-6).
- AC-2: The Firebase deletion retries at least once until success, `USER_NOT_FOUND` counting as success (FR-10.AC-3, FR-10.AC-10); after 24 h pending, `firebase_deletion_overdue` is logged daily with no raw UID.
- AC-3: A `marker_expire` job removes the marker 1 hour after the Firebase deletion succeeds.
- AC-4: Integration tests cover FR-10.AC-11 cases (a), (b) and (c) and SM-5.

### Story 9.2: Apple token revocation on deletion

```yaml
key: 9-2-apple-revocation
title: On-device Sign in with Apple revocation before account deletion
depends_on: [9-1-delete-account-api, 4-7-apple-sign-in]
touches: [mobile/lib/core/integrations/auth_apple/, mobile/lib/features/profile/]
sources: [appleid.apple.com]
```

As an Apple user, I want my Sign in with Apple link revoked when I delete my account (guideline 5.1.1(v)).

**Acceptance Criteria:**

- AC-1: At the deletion confirmation, an Apple user (iOS) re-authenticates with Apple natively, and the app passes the fresh authorization code to FlutterFire `revokeTokenWithAuthorizationCode`, up to 3 attempts (FR-10.AC-7, AD-20).
- AC-2: Whatever the revocation result, the app then calls `DELETE /me`; revocation never blocks deletion, and a failure is logged on the device without personal data.
- AC-3: Non-Apple users and Android skip this step; the server receives no Apple code or token.

### Story 9.3: Mobile delete account

```yaml
key: 9-3-mobile-delete-account
title: Delete-account confirmation and return to guest mode
depends_on: [9-1-delete-account-api, 4-8-sign-out-prefs]
touches: [mobile/lib/features/profile/, mobile/lib/core/auth/]
sources: []
```

As a user, I want a clear delete-account flow in Profile.

**Acceptance Criteria:**

- AC-1: One confirmation dialog states what is erased and that it cannot be undone (FR-10.AC-1, UX-DR16).
- AC-2: For Apple users, the on-device revocation of story 9-2 runs before `DELETE /me` (AD-20).
- AC-3: After deletion the app is in guest mode with user caches cleared and the catalogue intact (FR-10.AC-4).

### Story 9.4: Privacy, support and deletion web pages

```yaml
key: 9-4-public-web-pages
title: Static privacy policy, account-deletion and support pages
depends_on: []
touches: [web/, docs/compliance-register.md]
sources: []
```

As anyone, including someone who removed the app, I want public pages explaining privacy and how to delete my data.

**Acceptance Criteria:**

- AC-1: The deletion page explains the in-app path and a contact address, the 30-day completion for mailed requests, and the Facebook note of FR-10.AC-6 (FR-10.AC-5, FR-10.AC-6, FR-10.AC-8).
- AC-2: The privacy policy names every recipient of NFR-P3, the data of NFR-P1 and backup ageing (NFR-P2, NFR-P5).
- AC-3: A support contact address is published (FR-17.AC-10). Hosting is decided by Pacala (DevOps) in story 12-2.

## Epic 10: Support Simian (tips) and information screens

Anyone can tip $3, $5 or $10 through the native store, clearly separate from pretend checkout, and read credits, privacy and About.

### Story 10.1: Credits contract

```yaml
key: 10-1-contract-credits
title: Contract for public GET /credits
depends_on: [1-3-contract-catalogue]
touches: [backend/openapi/simian.yaml, mobile/packages/simian_api/]
sources: []
```

As the developer team, I want the credits endpoint in the contract first.

**Acceptance Criteria:**

- AC-1: Public `GET /credits` returns sources with licence and creators with source-page links, cursor-paginated.

### Story 10.2: Credits API

```yaml
key: 10-2-credits-api
title: Credits aggregation from product image rows
depends_on: [10-1-contract-credits, 1-4-catalogue-api]
touches: [backend/crates/store/src/catalogue/, backend/crates/api/src/credits/]
sources: []
```

As a guest, I want to see who made the photos.

**Acceptance Criteria:**

- AC-1: Credits come from `product_images` source, licence, creator and `source_url` (FR-52.AC-1).

### Story 10.3: Information screens

```yaml
key: 10-3-info-screens
title: Photo credits, privacy policy link and About screens
depends_on: [10-2-credits-api, 1-6-mobile-browse]
touches: [mobile/lib/features/settings/]
sources: []
```

As a guest, I want credits, privacy and About in Profile without an account.

**Acceptance Criteria:**

- AC-1: Photo credits lists sources and creators with links, for guests and users (FR-52.AC-1, FR-52.AC-2).
- AC-2: Privacy policy opens the store-listed URL in the external browser (FR-53.AC-1).
- AC-3: About shows name, version, that purchases are pretend and tips are real, "Support Simian" and the support contact (FR-53.AC-2, FR-17.AC-10).

### Story 10.4: Purchase listener and store adapters

```yaml
key: 10-4-tip-purchase-listener
title: StoreKit 2 and Play Billing adapters with a launch-time purchase listener
depends_on: [2-6-mobile-integration-gate]
touches: [mobile/lib/main.dart, mobile/lib/features/tip/data/, mobile/lib/core/integrations/tips_apple/, mobile/lib/core/integrations/tips_google/]
sources: []
```

As a supporter, I want every tip I make finished and thanked exactly once, even if the app was closed.

**Acceptance Criteria:**

- AC-1: The listener subscribes in `main()` before `runApp` (FR-50.AC-1, AD-11).
- AC-2: Completed purchases are finished (iOS) or consumed (Android) and thanked once, including ones completed while killed or via Ask to Buy; no transaction is thanked twice (FR-49.AC-1, FR-49.AC-2, FR-50.AC-2, FR-50.AC-3).
- AC-3: Every environment uses the fixed product IDs `simian.tip.3`, `simian.tip.5`, `simian.tip.10` (FR-47.AC-4); they are not flavor config.
- AC-4: No API call is made for a tip and nothing beyond what the SDK needs is kept; a lint test fails if `features/tip` imports the API client (FR-51.AC-1, FR-51.AC-2).

### Story 10.5: Tip sheet and entry points

```yaml
key: 10-5-tip-sheet
title: Support Simian sheet with store prices, real-money wording and outcomes
depends_on: [10-4-tip-purchase-listener, 5-6-mobile-checkout, 10-3-info-screens]
touches: [mobile/lib/features/tip/ui/, mobile/lib/features/checkout/ui/, mobile/lib/features/settings/]
sources: []
```

As a supporter, I want a clear, honest way to tip from Profile, About or after an order (UJ-3).

**Acceptance Criteria:**

- AC-1: The sheet opens after each order over the confirmation without blocking it, and from Profile → Support Simian and About for guests and users, with no account prompt (FR-46.AC-1–AC-3, FR-23.AC-2).
- AC-2: Prices are the store strings as returned, never hard-coded or converted; failure to load shows "Tips are unavailable right now" with retry (FR-47.AC-1–AC-3, FR-31.AC-4).
- AC-3: The real-payment line, "tip"/"support" wording and no external links hold (FR-48.AC-1–AC-5); the sheet shares no visual element with play cards (UX-DR10).
- AC-4: Pending, cancel, failure and offline behave per FR-49.AC-3–AC-6; "Not now" closes at once.

## Epic 11: The real catalogue: seeding and image pipeline

The owner fills each environment with 2,000–5,000 deterministic, brand-free products with licensed, re-hosted images.

### Story 11.1: Deterministic catalogue generator

```yaml
key: 11-1-catalogue-generator
title: Generate 2,000-5,000 brand-free products in English and Spanish deterministically
depends_on: [1-5-seed-fixture-catalogue]
touches: [backend/crates/seed/src/generate/, backend/data/brand-blocklist/, backend/data/templates/]
sources: []
```

As the owner, I want a realistic catalogue generated the same way every time.

**Acceptance Criteria:**

- AC-1: A run produces 2,000–5,000 products across the 8 categories (FR-58.AC-1), with no food, groceries or vehicle categories (FR-58.AC-3).
- AC-2: Titles follow the template; no text matches the brand blocklist (FR-58.AC-2); text exists in English and Spanish (FR-58.AC-6).
- AC-3: Prices follow FR-58.AC-4; the RNG is seeded per product id and two runs are byte-identical (FR-58.AC-5, SM-3).
- AC-4: Templates are repo files; no DummyJSON or FakeStoreAPI record reaches a public build (FR-58.AC-7).

### Story 11.2: Seeded reviews

```yaml
key: 11-2-seeded-reviews
title: Deterministic seeded reviews with matching ratings
depends_on: [11-1-catalogue-generator, 8-4-reviews-api]
touches: [backend/crates/seed/src/reviews_gen/]
sources: []
```

As a guest, I want products to carry plausible reviews.

**Acceptance Criteria:**

- AC-1: Seeded reviews are deterministic per product id with generated names, no real person's name (FR-59.AC-2).
- AC-2: Ratings are set through `recompute_rating` and match the seeded reviews (FR-59.AC-1, AD-18).

### Story 11.3: Image pipeline to R2

```yaml
key: 11-3-image-pipeline
title: Category-keyed image pools, resize to WebP, R2 upload with attribution
depends_on: [11-1-catalogue-generator, 2-4-system-blocks-holds]
touches: [backend/crates/seed/src/images/, backend/crates/integrations/src/r2/, backend/crates/integrations/src/image_sources/, backend/data/category-queries.yaml, backend/data/image-overrides.csv]
sources: [pixabay.com, openverse.org, r2.cloudflarestorage.com]
```

As the owner, I want every product to have licensed images served from our CDN.

**Acceptance Criteria:**

- AC-1: Images are found by the category → query map, never by title (FR-60.AC-1); pools of 30–60 per subcategory are dealt round-robin (FR-60.AC-2).
- AC-2: Each image is resized to 300 and 1200 px WebP, EXIF stripped, uploaded to `products/{product_id}/{index}.webp` (FR-60.AC-3); rows hold attribution and `alt_text` (FR-60.AC-4).
- AC-3: Only Pixabay and Openverse CC0/PDM results are used; Openverse results hosted outside approved domains are skipped and reported; no Unsplash (FR-62.AC-1, FR-62.AC-3, FR-62.AC-4).
- AC-4: The override CSV wins and must use approved hosts, else the seed fails before any call (FR-60.AC-5).
- AC-5: Re-runs create no duplicates or re-uploads, a warm local cache makes no image API calls, and calls follow the register limits (FR-61.AC-1–AC-3).

### Story 11.4: Seed verify step

```yaml
key: 11-4-seed-verify
title: simian-seed verify checks every product image on the CDN
depends_on: [11-3-image-pipeline]
touches: [backend/crates/seed/src/verify/]
sources: []
```

As the owner, I want the seed to fail loudly if any image is missing.

**Acceptance Criteria:**

- AC-1: Verify exits non-zero listing offenders when a product lacks an image or a `cdn_path` does not return 200 through `System::CdnPublic` (FR-61.AC-4, SM-3).
- AC-2: The CDN host comes from configuration; its register domain is added when the owner sets the custom domain.

### Story 11.5: Dev-only image and template sources

```yaml
key: 11-5-dev-sources
title: dev-sources feature with DummyJSON, FakeStoreAPI and Lorem Picsum fixtures
depends_on: [11-3-image-pipeline]
touches: [backend/crates/integrations/src/image_sources/dev/, backend/crates/seed/Cargo.toml, .github/workflows/ci.yml]
sources: [dummyjson.com, fakestoreapi.com, picsum.photos]
```

As a developer, I want quick placeholder data in dev only.

**Acceptance Criteria:**

- AC-1: The three dev sources compile only under the `dev-sources` cargo feature (FR-62.AC-2, AD-16).
- AC-2: A CI check fails if a public build enables `dev-sources` (FR-65.AC-2).

## Epic 12: Infrastructure, delivery and operations

Pacala (DevOps) defines every environment in Terraform, ships the API from GitHub Actions and gives the owner day-2 playbooks. Only the owner runs `terraform apply` and real playbooks (I-2).

### Story 12.1: Terraform for Simian on the shared Creative Sounds resources

```yaml
key: 12-1-terraform-azure
title: Rework Terraform to one prod root on the shared Creative Sounds resources
depends_on: [1-1-backend-scaffold]
touches: [terraform/, terraform/CLAUDE.md]
sources: [management.azure.com]
```

As the owner, I want Simian's Azure resources in code next to Creative Sounds without touching it (FR-66, ADR 0048).

**Acceptance Criteria:**

- AC-1: The Terraform merged in PR #24 is reworked to ADR 0048: the roots `envs/dev`, `envs/staging`, `envs/shared` and the `registry` module are removed; the roots are `bootstrap/` and `envs/prod/`; `AGENTS.md` `terraform_plan` commands are updated through an owner PR.
- AC-2: `cs-dev-rg`, `csdevpg`, `cs-dev-cae`, `creativesounds-dev-kv`, `creativesoundsacr`, `cs-dev-vnet` and `creativesoundstfstate` are `data` sources only; a test or check fails if any of them is a managed `resource`.
- AC-3: Simian owns the `simian` database on `csdevpg`, the container app `simian-api` in `cs-dev-cae` (`api_replicas` default 1 sets min and max, FR-66.AC-2; probes `/healthz` and `/readyz`), its identity `simian-api-id` with AcrPull on `creativesoundsacr` and Key Vault Secrets User per `simian-*` secret, all tagged `project=simian`, `env=prod` (I-8); no PostgreSQL firewall rule (private endpoint).
- AC-4: The backend is `azurerm` in container `simian-tfstate` of `creativesoundstfstate`, key `prod.tfstate`; `bootstrap/` creates that container and the OIDC identities; `terraform fmt`, `validate` and `plan` succeed (FR-66.AC-3).
- AC-5: Log Analytics and every alert rule are behind `enable_log_analytics` (default `false`); `terraform/CLAUDE.md` documents the owner's `cs-dev-cae` log-destination step for when it is turned on, and the VPN requirement for secret values and Ansible.

### Story 12.2: Edge, CDN domain and web pages hosting

```yaml
key: 12-2-terraform-edge
title: Cloudflare proxy rate-limit rule, origin-auth header, ingress allowlist and R2 custom domain
depends_on: [12-1-terraform-azure]
touches: [terraform/modules/edge/, terraform/envs/]
sources: [api.cloudflare.com]
```

As the owner, I want public endpoints protected at the edge and images served from our domain.

**Acceptance Criteria:**

- AC-1: One rate-limit rule of 300 requests per 10 s per IP on the API hostname (FR-56.AC-1, AD-14); a scripted UJ-1 load test never hits it (FR-56.AC-2).
- AC-2: A request rule injects `X-Origin-Auth` from Key Vault; ingress accepts only Cloudflare ranges; the API rejects requests without the header.
- AC-3: R2 is served through a custom domain, never `r2.dev`; the static pages of story 9-4 are hosted (NFR-S1).

### Story 12.3: Product CI jobs

```yaml
key: 12-3-ci-product-jobs
title: CI jobs for backend, mobile, contract and terraform checks
depends_on: [1-1-backend-scaffold, 1-2-mobile-scaffold, 1-3-contract-catalogue]
touches: [.github/workflows/ci.yml]
sources: []
```

As the developer team, I want every product change checked in CI under the aggregate `ci` job.

**Acceptance Criteria:**

- AC-1: Jobs run Rust fmt, clippy and tests with a PostgreSQL service, Flutter analyze and tests, client-regeneration diff, `approvals.g.dart` staleness and `terraform validate`; all feed the `ci` aggregate.
- AC-2: The owner adds the product commands to the `sdlc-commands` block through an owner PR (AGENTS.md owner TODO).

### Story 12.4: Build, image and deploy workflows

```yaml
key: 12-4-deploy-workflows
title: Build API image, push to the shared ACR and deploy prod by digest on approval
depends_on: [12-1-terraform-azure, 12-3-ci-product-jobs]
touches: [.github/workflows/deploy.yml, backend/Dockerfile]
sources: [management.azure.com]
```

As the owner, I want merges to `main` deployed safely.

**Acceptance Criteria:**

- AC-1: Images go to `creativesoundsacr` as `simian/api`, tagged with the git SHA and deployed by digest via GitHub OIDC (AD-17).
- AC-2: `prod` deploys after a merge to `main` behind a manual environment approval (I-7); there is no other Azure environment.
- AC-3: Mobile flavor builds for `dev` and `prod` are produced as artifacts with no value crossing environments (FR-65.AC-1).

### Story 12.5: Alert rules

```yaml
key: 12-5-alert-rules
title: Log Analytics alert rules mailing the owner, tied to the alerts enum
depends_on: [12-1-terraform-azure, 2-4-system-blocks-holds, 9-1-delete-account-api]
touches: [terraform/modules/observability/, backend/crates/domain/src/alerts.rs]
sources: []
```

As the owner, I want to be mailed when a system is blocked or a deletion is overdue.

**Acceptance Criteria:**

- AC-1: One rule per `alerts` event (`external_system_blocked`, `external_system_throttled`, `firebase_deletion_overdue`, `job_stuck`); a test ties the rules to the enum (AD-19).
- AC-2: All rules and the workspace are created only when `enable_log_analytics = true` (default `false`, ADR 0048); with the flag off, `terraform plan` creates none of them.

### Story 12.6: Backup and restore playbooks

```yaml
key: 12-6-ansible-backup-restore
title: Ansible inventories, pg_dump backup, restore and restore-test playbooks
depends_on: [12-1-terraform-azure]
touches: [ansible/, ansible/CLAUDE.md]
sources: [management.azure.com]
```

As the owner, I want backups proven restorable before launch (NFR-R3).

**Acceptance Criteria:**

- AC-1: Playbooks back up to Azure storage with 30-day retention, restore into a new or existing database and run a restore test (FR-67.AC-1).
- AC-2: One inventory, `prod`, schedule and retention variables, `--check` where supported; `ansible-lint` and `--syntax-check` pass (FR-67.AC-6). Playbooks act only on the `simian` database on `csdevpg`, its roles and `simian-*` secrets, never on Creative Sounds' database `cs`.
- AC-3: Playbooks use only Azure APIs and PostgreSQL over the owner's VPN into `cs-dev-vnet`, never SSH; no secret in repo, inventories or logs (FR-67.AC-7).

### Story 12.7: Database roles and password rotation playbooks

```yaml
key: 12-7-ansible-db-roles-rotation
title: Read-only role management and database password rotation via Key Vault
depends_on: [12-6-ansible-backup-restore]
touches: [ansible/playbooks/, ansible/roles/]
sources: [management.azure.com]
```

As the owner, I want read-only users and password rotation without downtime.

**Acceptance Criteria:**

- AC-1: Create, list and remove read-only roles limited to named tables (FR-67.AC-2).
- AC-2: Rotate app and read-only passwords, write them to the `simian-*` secrets in Key Vault and refresh the container app with no downtime (FR-67.AC-3).

### Story 12.8: TLS and Key Vault rotation playbooks

```yaml
key: 12-8-ansible-tls-keyvault
title: TLS certificate renewal and Key Vault secret/key rotation playbooks
depends_on: [12-6-ansible-backup-restore]
touches: [ansible/playbooks/, ansible/roles/]
sources: [management.azure.com]
```

As the owner, I want certificates and keys rotated safely.

**Acceptance Criteria:**

- AC-1: Renew or replace the API certificate, update the custom domain binding and report near-expiry certificates (FR-67.AC-4).
- AC-2: Rotate Key Vault secrets and keys, keep the previous version until the app switched, then disable it (FR-67.AC-5).

## Epic 13: Store presence and release readiness

Simian is ready for both stores: honest listings, matching privacy declarations and proven accessible journeys.

### Story 13.1: Store listing texts and assets

```yaml
key: 13-1-store-listings
title: App Store and Google Play texts, icons, feature graphic and screenshot plan
depends_on: [1-7-brand-theme]
touches: [store/, mobile/assets/brand/, mobile/android/app/src/main/res/, mobile/ios/Runner/Assets.xcassets/]
sources: []
```

As the owner, I want listings that present Simian honestly as a complete entertainment app.

**Acceptance Criteria:**

- AC-1: Texts exist for both stores within character limits, English and Spanish (FR-63.AC-1).
- AC-2: They state purchases are pretend and tips are optional real payments, never "demo", "test", "beta" or "trial", with no third-party marketplace names (FR-63.AC-2, FR-63.AC-3); a test checks the forbidden words.
- AC-3: Privacy and deletion URLs and the support contact are listed; category Entertainment (FR-63.AC-4, FR-63.AC-5, FR-17.AC-10).
- AC-4: The assets of FR-63.AC-6 exist (UX-DR18).

### Story 13.2: Privacy declarations and processing record

```yaml
key: 13-2-privacy-declarations  # gitleaks:allow (story key, false positive; ADR 0024 exception approved by the owner 2026-12-05)
title: Apple privacy label, Play Data safety answers and the data processing record
depends_on: [9-4-public-web-pages]
touches: [store/privacy/, docs/compliance-register.md]
sources: []
```

As the owner, I want store privacy answers that match what the app really does.

**Acceptance Criteria:**

- AC-1: The privacy label and Data safety answers match NFR-P1 and declare identity data shared with providers; tips are not purchase history (NFR-P4, NFR-P6).
- AC-2: The processing record lists every NFR-P3 system with data, purpose, legal basis and retention, for Veronel (Security & Compliance) to check and the owner to approve.
- AC-3: Audience declarations are 13+ (NFR-P7).

### Story 13.3: End-to-end journeys and accessibility audit

```yaml
key: 13-3-e2e-accessibility
title: Automated UJ-1 to UJ-4 journeys on both platforms and accessibility checks
depends_on: [5-6-mobile-checkout, 6-3-map-tracking, 9-3-mobile-delete-account, 10-5-tip-sheet]
touches: [mobile/integration_test/, mobile/test/a11y/]
sources: []
```

As the owner, I want the core loop proven end to end and accessible (SM-2, SM-6).

**Acceptance Criteria:**

- AC-1: UJ-1 to UJ-4 run as automated tests on iOS and Android against a dev backend with fake providers, with no dead end (SM-2).
- AC-2: Automated checks cover labels, 44 pt / 48 dp targets and 200% text on every screen (NFR-A2–A4, UX-DR17); a manual VoiceOver/TalkBack audit checklist is produced for Eufrosina (QA).
- AC-3: A grep test fails on urgency wording ("hurry", "only N left", "ends soon", "last chance") and on "donation" in ARB files (FR-48.AC-2, FR-64.AC-3).
