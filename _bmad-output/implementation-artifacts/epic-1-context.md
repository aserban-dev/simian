# Epic 1 Context: Walking skeleton: a guest browses the catalogue

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A guest opens the app, sees the category grid, drills into a listing and opens a product, served by the Rust API from PostgreSQL through the OpenAPI contract. The epic proves every layer end to end (backend workspace, contract, catalogue API, seed fixtures, Flutter scaffold, brand theme) before features are added, so later stories only plug into an established structure.

## Stories

- Story 1.1: Backend workspace scaffold
- Story 1.2: Mobile app scaffold
- Story 1.3: Catalogue contract
- Story 1.4: Catalogue schema and read API
- Story 1.5: Seed CLI skeleton with fixture catalogue
- Story 1.6: Mobile browse: home, listing and product detail
- Story 1.7: Brand theme and design tokens

## Requirements & Constraints

- A fresh install opens Home with no sign-in prompt; guests browse categories, listings and product detail freely.
- No user-facing string is hard-coded outside localisation files; English and Spanish ship, every locale falls back to English.
- Each environment (dev, staging, prod) has its own API base URL, Firebase project and Maps key; no value from one environment may be compiled into another. Dev-only sources and debug providers are absent from prod builds.
- Accessibility floor: WCAG AA contrast (checked by an automated test over every text/background pair, both themes), 200% text usable, 44 pt / 48 dp touch targets, labelled elements.
- Missing values are `null`, never `0`, `""` or `-1` (a product with no ratings has `rating_average: null`).
- Prices are integer EUR minor units (`*_eur_minor`) on the wire; until the currency story, the UI shows EUR.
- Images are R2 paths only; the client joins them with the configured CDN base URL. Only the CDN host is fetched.
- Bundled fonts must have licences permitting bundling, recorded beside the font files.
- Nothing contacts an external system not marked Approved in the source register; all Epic 1 stories use fakes in tests.

## Technical Decisions

Mobile (Story 1.2, 1.6, 1.7):

- Flutter stable, pinned in `mobile/.fvmrc`; packages pinned by `mobile/pubspec.lock`. Bind the newest stable versions at scaffold time with a web check (the spine did not verify versions). Applies to Riverpod, go_router, Drift, cached_network_image and the FlutterFire/maps/purchase packages when they are added.
- Flavors: `ios` and `android` x `dev`/`staging`/`prod`. Config comes from `mobile/config/{dev,staging,prod}.json` via `--dart-define-from-file=config/<env>.json`; nothing env-specific in code. Without a cached `/config`, flavor-compiled defaults apply.
- Layout: feature-first and layered, `lib/features/<f>/{data,domain,ui}` over `lib/core/`. Feature folders are singular (`order`, `catalogue`); Dart files `snake_case.dart`. A feature never imports another feature's `data` or `ui`; sharing goes through `core/`.
- `core/` contains: `api` (wraps the generated client), `store` (Drift), `config`, `errors`, `l10n`, `ui/adaptive`, and later `auth`, `currency`, `delivery`, `integrations`. `lib/main.dart` does flavor bootstrap (later also the purchase listener before `runApp`, and Firebase init only via the `firebase_core` adapter).
- State: Riverpod. Navigation and deep links: `go_router` only. Only repositories write Drift; UI reads providers.
- Drift: one database, two scopes. `catalogue` (categories, products, rates, config; TTL; survives sign-out; also device language, currency, hidden reviewers) and `user` (cart, orders, addresses, wishlist, profile; wiped only by the future `UserSession`). Repositories expose streams: emit cache, fetch, upsert.
- Localisation: ARB files only (English template, Spanish, English fallback); a test fails on a hard-coded user-facing string. Copy and voice live in ARB.
- Adaptive widgets in `core/ui/adaptive` choose Cupertino or Material by platform.
- Generated client `mobile/packages/simian_api/` is produced from the contract (`openapi-generator`, `dart-dio`, pinned CLI version) and never hand-edited. `core/api` wraps it. Errors map via one `core/errors` mapper from problem `code` (enum: `unauthenticated`, `not_found`, `validation_failed`, `price_changed`, `card_declined`, `geocode_no_match`, `rate_limited`, `integrity_required`, `unavailable`, `internal`) plus `offline`/`unreachable`; unknown codes show the generic retry message.
- Auth headers (later): `Authorization: Bearer`, `X-Firebase-AppCheck`, `Idempotency-Key`. Catalogue endpoints are public.
- Each top-level part has a `CLAUDE.md`: `mobile/CLAUDE.md` records build, analyze and test commands.
- Theme (1.7): one theme in `core/ui` fed by DESIGN.md tokens (colours light/dark, typography, spacing, shapes, elevation); fonts in `mobile/assets/fonts/`, brand assets in `mobile/assets/brand/`; contrast test in `mobile/test/core/ui/`.
- Time is RFC 3339 UTC on the wire, formatted in device time zone only at the UI edge. IDs are UUID strings. JSON fields `snake_case`.

Backend and contract (Stories 1.1, 1.3, 1.4, 1.5):

- Cargo workspace `backend/crates/{domain,store,integrations,api,seed}`; `domain` depends on no workspace crate and does no I/O; `store` and `integrations` depend on `domain`; `api` depends on `domain`, `store`, `integrations` and never on `seed`; `seed` (binary `simian-seed`) uses `domain`, `store`, `integrations`. A test enforces directions. One owning `store` module per table.
- Pins: `backend/rust-toolchain.toml` and `Cargo.lock`. Stack: axum, tokio, sqlx (postgres, rustls), tracing. `/healthz` liveness; `/readyz` pings the DB.
- Migrations in `backend/migrations/`: sqlx, forward-only, numbered, run at API startup under an advisory lock. Seeding is never a migration and the API has no seeding path.
- Logging: `tracing` JSON to stdout with only allowlisted fields (`ts`, `level`, `target`, `event`, `request_id`, `route` as the matched template, `method`, `status`, `duration_ms`, `system`, `attempt`, `error_code`, `job_kind`, `job_id`, `reason_code`, `retry_at`); a test fails on any other field.
- Contract: hand-written OpenAPI 3.0.3 at `backend/openapi/simian.yaml`, changed first. Errors are `application/problem+json` `{type, title, status, code}`. A route test asserts the YAML path/method set equals the axum router's; integration tests validate responses against the schema; a Dart test proves nullable and enum fields round-trip.
- Catalogue: text in `*_translations(entity_id, lang, ...)` with English row as per-field fallback; all lists use opaque keyset cursors encoding (sort key, id) with id as tie-break, never offset. Tables: `categories`, `products`, `product_translations`, `category_translations`, `product_images` (paths only, `sort_order`). Product ids are UUID v5 from the seed key; two seed runs give identical rows.
- Seed: `simian-seed seed --fixture` loads 8 top-level categories, subcategories and about 50 products with translations and placeholder image paths from `backend/data/fixtures/`, no network; DB settings from env/config (`SIMIAN_*`), no secrets in the repo; re-runs create no duplicates.

## UX & Interaction Patterns

- Four tabs: Shop, Basket, Orders, Profile. Bottom bar on phones, navigation rail on expanded tablets. Settings rows sit in Profile.
- Product card is one accessible element with no add-to-basket; shows image, title, price, discount, rating. Listing scrolls infinitely, ends with "That's everything", shows skeleton cards while loading (shimmer off under Reduce Motion). Grids: 2 columns on phones, 4-5 on tablets.
- Product detail: swipeable image carousel with a "3 of 4" label, `alt_text` as labels, thumbnail/detail image variants with disk cache, placeholder and fallback.
- Tablet master-detail for Shop (listing | detail) at medium-landscape and expanded widths; pushed screens on compact. Sheets become centred dialogs (max 560 dp) on expanded widths (full adaptive work is Story 3.8).
- Motion 200-300 ms; platform back behaviour; no gesture-only actions.

## Cross-Story Dependencies

- 1.3 depends on 1.1 and 1.2; 1.4 on 1.3; 1.5 on 1.4; 1.6 on 1.3 and 1.7; 1.7 on 1.2. Stories 1.1 and 1.2 have no dependencies.
- Later epics build on this epic: every contract change is its own story that regenerates `simian_api`; Epic 2 adds the mobile `IntegrationGate` and `core/config`; Epic 3 adds currency (`core/currency`), offline TTL behaviour, search and `core/errors` copy; Epic 4 adds `UserSession` and `core/auth`; Story 6.1 adds `core/delivery`. Keep the `core/` and Drift scope structure stable for them.
