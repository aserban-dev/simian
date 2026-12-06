# Epic 1 Context: Walking skeleton: a guest browses the catalogue

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A guest opens the app with no sign-in, sees the category grid, drills into a listing and opens a product, all served by the Rust API from PostgreSQL through the OpenAPI contract. The epic proves every layer end to end (backend workspace, contract, mobile app, deterministic fixture catalogue, brand theme) before features are added.

## Stories

- Story 1.1: Backend workspace scaffold
- Story 1.2: Mobile app scaffold
- Story 1.3: Catalogue contract
- Story 1.4: Catalogue schema and read API
- Story 1.5: Seed CLI skeleton with fixture catalogue
- Story 1.6: Mobile browse: home, listing and product detail
- Story 1.7: Brand theme and design tokens

## Requirements & Constraints

- Browsing is public: no sign-in prompt on a fresh install; the catalogue is readable without authentication.
- Home shows 8 top-level categories with localised names and images; drill-down leads to subcategories and leaf listings; listings scroll infinitely and end with a "That's everything" marker, with skeleton cards while loading.
- Product cards show image, title, display price, discount and rating as one accessible element; product detail has a swipeable image carousel with an "N of M" label, text, price and rating.
- Text is localised per field (English and Spanish) with English fallback; all user-facing strings live in ARB files (no hard-coded strings).
- Missing values are null, never 0 or empty: a product with no ratings has a null average and shows "No ratings yet".
- Images use thumbnail/detail variants with disk cache, placeholder, fallback and alt-text labels; the client only fetches the public CDN host.
- Until currency conversion lands (story 3-3), prices display as EUR from integer minor units.
- Accessibility: palette text/background pairs meet WCAG AA in light and dark; bundled font licences are recorded.
- Seeding is never in the API or a migration; the fixture seed needs no network, is deterministic (UUID v5 product ids) and idempotent.

## Technical Decisions

- Contract-first: `backend/openapi/simian.yaml` (hand-written OpenAPI 3.0.3) is the only shared shape; change it first. The Dart client in `mobile/packages/simian_api/` is generated (`openapi-generator` dart-dio, pinned) and never hand-edited. Tests assert the YAML path/method set equals the axum router's and every response validates against the schema.
- Money is `*_eur_minor` i64 on the wire; display formatting is client-only.
- Errors are `application/problem+json` with a stable `code` enum; the client maps codes to localised copy in one `core/errors` mapper.
- Catalogue: per-language `*_translations` rows with English fallback, PostgreSQL FTS, opaque keyset cursor (sort key, id), no offset pagination; images are R2 paths that the client joins with the CDN base URL.
- Backend: hexagonal Cargo workspace (`api` -> `domain` <- `store`, `integrations`; `seed` over `domain` + `store`; `api` never depends on `seed`; `domain` does no I/O). Each table has one owning `store` module (`store::catalogue`).
- Mobile: feature-first layered (`features/<f>/{data,domain,ui}` over `core/`); a feature never imports another feature's data or ui. Riverpod for state, `go_router` for navigation, Drift with `catalogue` and `user` scopes; only repositories write Drift, UI reads providers; repositories expose streams (emit cache, fetch, upsert).
- Adaptive widgets in `core/ui/adaptive` choose Cupertino or Material; one theme in `core/ui` built from DESIGN.md tokens.
- Mobile config only from `config/<env>.json` via `--dart-define-from-file`; names are snake_case, JSON fields snake_case, IDs UUID.
- Logs: allowlisted fields only (C-9).

## UX & Interaction Patterns

- Four-tab shell: Shop, Basket, Orders, Profile; Home is the Shop tab with the category grid.
- Loading uses skeleton cards; list end shows "That's everything"; carousel shows position label.
- Light and dark themes from one token set; cards are a single accessible element.

## Cross-Story Dependencies

- 1.3 depends on 1.1 and 1.2; 1.4 on 1.3; 1.5 on 1.4; 1.7 on 1.2; 1.6 on 1.3 and 1.7 (it consumes the generated client and the theme).
- Story 1.6 also relies on the API of 1.4 and the fixture data of 1.5 to run end to end.
- Later: story 3-3 adds currency conversion on top of EUR display; Epic 2 adds the integration gate and kill switches that the image loader and config will use.
