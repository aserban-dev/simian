# backend

Rust Cargo workspace for the simian API (axum, tokio, sqlx/PostgreSQL, tracing). Toolchain pinned in `rust-toolchain.toml`; dependency versions pinned in `Cargo.lock`.

## Commands (run in `backend/`)

- Format: `cargo fmt --all --check`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Test: `DATABASE_URL=… SQLX_OFFLINE=true cargo test --workspace --no-fail-fast`
- DB-backed tests use `#[sqlx::test]` (C-B1): set `DATABASE_URL` to a PostgreSQL 16 server (the shared server's version, ADR 0048) whose user may create databases; each test gets its own fresh database. Without `DATABASE_URL` those tests fail, they are not skipped; `--no-fail-fast` still runs every other test binary.
- Checked queries (`sqlx::query!`, C-B5) build offline from `.sqlx/` (workspace root). With `DATABASE_URL` set at build time and `SQLX_OFFLINE` unset, they are checked against that database instead; the `sqlx::test` server is not migrated, so set `SQLX_OFFLINE=true` when running tests. After adding or changing a query, run `cargo sqlx prepare --workspace` (sqlx-cli 0.9, `--no-default-features --features rustls,postgres`) with `DATABASE_URL` pointing at a migrated database, and commit `.sqlx/`.
- CI job `backend` (story 12-3) runs fmt, clippy and every test against a `postgres:16` service with `DATABASE_URL` set. Pitfall: the orchestrator's `tests` gate does not run them yet, so a story learns about a red cargo check only at `ci_green`. Run them yourself before handing off.
- Run the API: `cargo run -p simian-api` with `SIMIAN_DATABASE_URL` (required), `SIMIAN_BIND_ADDR` (default `0.0.0.0:8080`) and `SIMIAN_DB_TIMEOUT_MS` (default 2000).

## Seed (story 1-5)

- Load the fixture catalogue: `cargo run -p simian-seed -- seed --fixture` with `SIMIAN_DATABASE_URL` (required) and `SIMIAN_DB_TIMEOUT_MS` (default 2000). It applies pending migrations (advisory lock), then upserts the fixture in one transaction; re-running leaves identical rows. Prints only counts (`categories=… products=… images=…`) or an error code (`config_missing`, `config_invalid`, `fixture_parse`, `fixture_invalid`, `db_unavailable`, `db_timeout`). Exit codes: 0 ok, 1 failure, 2 usage, 3 outbound blocked, not approved or throttled (story 2-4).
- The fixture is `data/fixtures/catalogue.json` (8 top-level categories, two levels, 48 products, `en` and `es` text, relative CDN image paths), embedded with `include_str!`; `crates/seed/src/fixture.rs` validates it against the table CHECKs. Ids are UUID v5 of `fixture::NAMESPACE` and `category:<key>` / `product:<key>`, so changing a key creates a new row and leaves the old one (the seed never deletes categories or products; it only deletes a product's images beyond its list).
- Set one flag (story 2-2): `cargo run -p simian-seed -- flags set <key> <json-value>` with `SIMIAN_DATABASE_URL`. The key and value are validated first (`flag_unknown`, `flag_invalid`, exit 1, nothing written); it never applies migrations. See "Flags and `GET /config`" below.
- Clear a block (story 2-4): `cargo run -p simian-seed -- systems unblock <system>` with `SIMIAN_DATABASE_URL`. An unknown name is `system_unknown`, exit 1, before any database call. An outbound `Blocked`, `NotApproved` or `Throttled` error exits 3. See "System holds, throttle events and blocks" below.
- The SQL is `simian_store::catalogue::upsert_catalogue`. Pitfall: its `.sqlx/` files were written by hand and the seed's DB tests (`crates/seed/tests/seed.rs`) have not run against PostgreSQL yet; run `cargo sqlx prepare --workspace --check` and the tests with `DATABASE_URL` before building on them.

## Crates and dependency directions (AD-1, AD-2)

| Crate | Path | May depend on |
|---|---|---|
| `simian-domain` | `crates/domain` | no workspace crate; pure rules and ports, no I/O |
| `simian-store` | `crates/store` | `simian-domain` (sqlx adapters; each table has one owning module) |
| `simian-integrations` | `crates/integrations` | `simian-domain` (external-system adapters) |
| `simian-api` (lib + `simian-api` bin) | `crates/api` | `simian-domain`, `simian-store`, `simian-integrations` |
| `simian-seed` (`simian-seed` bin) | `crates/seed` | `simian-domain`, `simian-store`, `simian-integrations` |

`crates/api/tests/dependency_direction.rs` enforces this table from `cargo metadata`; a new crate needs a row in its `ALLOWED` list. `api` never depends on `seed`, and the API has no seeding code path.

## Rules

- Config comes only from `SIMIAN_*` environment variables; nothing secret in code or tests (C-4).
- Every DB call has its own timeout (C-8): use `simian_store::ping`-style `tokio::time::timeout` wrappers and the pool's `acquire_timeout`.
- Logging (C-9): log with `info!(event = "…", …)` using only the allowlisted fields in `crates/api/src/telemetry.rs` (`ALLOWED_FIELDS`). The JSON layer drops every other field, including the free-text message, so never rely on message text. `route` is the `MatchedPath` template. Never log URLs, DB URLs, headers, bodies, raw paths or user data.
- Library errors are `thiserror` enums with a stable `code()` (C-B6); `api` maps them once to `application/problem+json` `{type, title, status, code}`.
- Migrations: `migrations/NNNN_snake_name.sql`, forward-only (no `.down.sql`/`.up.sql`), numbers unique and increasing. The API applies pending ones at startup through `simian_store::MIGRATOR` with advisory locking on; a migration failure exits non-zero. Seeding is never a migration.
- Tests are named with the AC id they cover (T-1); no sleeps or wall-clock assertions (T-5).

## API contract (story 1-3, C-B3, ADR 0029, ADR 0037)

- `openapi/simian.yaml` (OpenAPI 3.0.3, hand-written) is the only contract. Change it first, then regenerate the Dart client (`mobile/packages/simian_api/`, see `mobile/CLAUDE.md`) and change the server in the same PR.
- The router is built from one table, `ROUTES` (method + path template) in `crates/api/src/lib.rs`. A new route goes into `ROUTES`, never straight onto the `Router`.
- `crates/api/tests/contract_routes.rs` (no database needed: `cargo test -p simian-api --test contract_routes`) checks that the YAML's path/method set, minus pending operations, equals `ROUTES`; that pending operations are absent from `ROUTES` and return 404; and that other methods on a served path return 405.
- An operation the server does not serve yet carries `x-simian-pending: <story key>`. Pending now: `GET /currencies` (`3-3-currency-service`, story 3-1; `crates/api/tests/contract_search.rs` checks its shape, the `CurrencyRate` items and the search parameters of `GET /products`), `GET /me` and `PATCH /me` (`4-2-auth-extractor`), and `DELETE /me` (`9-1-delete-account-api`) (story 4-1), and `POST /me/devices` and `POST /me/devices/unregister` (`7-2-push-backend`, story 7-1), `GET|POST /me/addresses` and `PATCH|DELETE /me/addresses/{id}` (`5-3-addresses-api`), and `POST|GET /orders` and `GET /orders/{id}` (`5-5-orders-api`) (story 5-1), `GET /me/wishlist` and `GET|PUT|DELETE /me/wishlist/{product_id}` (`8-2-wishlist-api`), and `GET /products/{id}/reviews`, `GET|PUT /products/{id}/reviews/mine` and `POST /reviews/{id}/report` (`8-4-reviews-api`) (story 8-1). The story that serves it must remove the marker, or `contract_routes` fails. Never add a stub handler to make a pending operation pass.
- `GET /config` (story 2-1, ADR 0040, AD-15) is public (`security: []`) and returns `ClientConfig`. Each dotted client key is the JSON path of a required, non-nullable boolean (`auth.providers.apple` is `{"auth":{"providers":{"apple":…}}}`); `FeatureSwitch {enabled}` is shared by `maps`, `push`, `tips`, `images` and `integrity`. `ratelimit` holds `user_per_minute`, `user_burst`, `orders_per_minute` and `reviews_per_minute`, integers from 1 up to the AD-14 default (120, 30, 10, 10), since limits can only be lowered. `systems.<system>.*` keys are server-only and never in the response. Story 2-2 serves it (see "Flags and `GET /config`" below); `crates/api/tests/contract_config.rs` (no database) checks the key paths, types, bounds and required flags in the YAML, that the served body has exactly the contract's leaf set, and that the catalogue's limit defaults equal the `RateLimits` maximums.
- Search and rates (story 3-1, ADR 0030, AD-4): `GET /products` has optional `q` (1–200 chars; blank is 400 field `q`), `category` (includes descendants), `min_price_minor`/`max_price_minor` (≥ 0, display-currency minor units, not `_eur_`; each needs `currency`, else 400 field `currency`; max below min is 400 field `max_price_minor`), `currency` (the `Currency` enum), `min_rating` (1–5) and `sort` (`ProductSort`: `price_asc`, `price_desc`, `rating`, `newest`; default `newest`, `id` tie-break; no relevance sort); a `cursor` is valid only with the q, filters, currency, sort and lang that produced it, else 400 field `cursor`. Story 3-2 serves these parameters. `GET /currencies` (`listCurrencies`, public) returns `CurrencyList` `{items: [CurrencyRate {code, rate_ppm int64 ≥ 1, minor_digits int32 0–3}]}` for EUR, USD and GBP. `rate_ppm` is target minor units per one EUR minor unit × 1 000 000 (EUR = 1 000 000).
- `openapi/currency-vectors.json` holds the AD-4 vectors (unit, line, total and widened filter bounds), each with its own `rate_ppm`. `crates/api/tests/contract_search.rs` (no database) runs them through a reference integer converter in the test. `domain::currency` (story 3-3) and `mobile/lib/core/currency` must run the same file. Do not edit a vector to make an implementation pass.
- Pitfall: the ADR 0030 floor/ceil widening of filter bounds covers the display rounding margin only when `rate_ppm` > 500 000. v1 rates are 850 000–1 100 000. A weaker currency or a live rate needs the rule widened (deferred from story 3-1).
- `/me` (story 4-1): every operation has `security: [{bearerAuth: [], appCheck: []}]`. `bearerAuth` is an http bearer Firebase ID token; `appCheck` is the `X-Firebase-AppCheck` header, enforced only while `integrity.enabled` is on. `GET` and `PATCH` return `Me` (`display_name`, `email`, `avatar_url` nullable provider values; `language` en|es; `currency` EUR|USD|GBP; `notifications_enabled`); `PATCH` takes `MePatch` (the three preferences, all optional, `minProperties: 1`, else 400 `validation_failed`); `DELETE` has no request body and returns 204. The shared 401 `Unauthenticated` response carries code `unauthenticated` (ID token) or `integrity_required` (App Check). No user id in `Me` and no Apple path or field (AD-20). `crates/api/tests/contract_identity.rs` (no database) checks this in the YAML, and that `/me`, every `/me/…`, every `/orders…`, `/products/{id}/reviews/mine` and `/reviews/{id}/report` operation carry exactly these two schemes while every other operation is public, so stories 4-2 and 9-1 must keep it passing. A new secured path outside `/me` must be added to that test's `secured` list (story 8-1).
- `/me/devices` (story 7-1, AD-11, AD-18): `POST /me/devices` (`registerDevice`) ties an FCM token to the caller, reassigning it if another user holds it; `POST /me/devices/unregister` (`unregisterDevice`) removes it and also answers 204 when the token is unknown or held by someone else, so the answer never reveals who holds a token. Both take a required `DeviceToken` body (`token`, string 1–4096 chars, `additionalProperties: false`), answer 204 with no content, use `/me` security, and declare 400 `ValidationFailed`, 401, 429, 500 and 503. The token is never in a path, query or header (unregister is a `POST`, not `DELETE …/{token}`), and no response carries a token or user id. `crates/api/tests/contract_devices.rs` (no database) checks this in the YAML, so story 7-2 must keep it passing when it removes the marker.
- Addresses and orders (story 5-1, ADR 0034, AD-8, AD-10, AD-12): all use `/me` security and declare 401, 429, 500 and 503.
  - `/me/addresses`: `GET` returns `AddressList {items}` (no paging); `POST` takes `AddressCreate` and returns 201 `Address` (with `location: GeoPoint`); `PATCH /me/addresses/{id}` takes `AddressPatch` (all optional, `minProperties: 1`); `DELETE` has no body and returns 204. Geocoding runs only on `POST` and `PATCH`; no match is 422 `GeocodeNoMatch` (code `geocode_no_match`). `country` is ISO 3166-1 alpha-2. Another user's address is 404.
  - `POST /orders` (`createOrder`) requires the `IdempotencyKey` header parameter (`Idempotency-Key`, uuid) and an `OrderCreate` (`currency`, `displayed_total_minor`, `play_card_id`, `address_id`, 1–50 `lines` of `{product_id, quantity 1–10}`). It returns 201 `Order`, or 200 with the original `Order` on a replayed key. A server total that differs is 409 `PriceChanged` (code `price_changed`, with `Problem.price_change {currency, lines: [QuotedLine], total_display_minor}`); `play_card_id: decline` is 402 `CardDeclined` (code `card_declined`).
  - `GET /orders` (`listOrders`, opaque `cursor`, newest first) returns `OrderPage {items: [OrderSummary], next_cursor}`; `GET /orders/{id}` returns `Order` (`number` `SIM-` + 8 Crockford chars, `processing_at`, `shipped_at`, `out_for_delivery_at`, `delivered_at`, `currency`, `rate_ppm`, `total_display_minor`, `address` snapshot, `origin: Warehouse`, `destination: GeoPoint`, line snapshots with nullable `image`).
  - Never add a card number, expiry or CVC (FR-22.AC-1), a stored stage, status or parcel position (AD-8: the device derives them), or a user id. `play_card_id` is stored but not returned.
  - Money: `*_eur_minor` for EUR, `*_display_minor` or `displayed_total_minor` for the order's display currency, all int64. `contract_catalogue.rs` `ac1_money_is_eur_minor_int64` enforces these names. `crates/api/tests/contract_orders.rs` (no database) checks the rest in the YAML, so stories 5-3 and 5-5 must keep it passing when they remove the markers.
- Wishlist and reviews (story 8-1, AD-18, FR-17, FR-34): every operation except the public `GET /products/{id}/reviews` uses `/me` security; all declare 400, 429, 500 and 503, and the secured ones 401.
  - `/me/wishlist`: `GET` (`listWishlist`, `lang`) returns `WishlistList {items: [ProductSummary]}`, newest saved first, no paging. `/me/wishlist/{product_id}` (uuid): `GET` (`getWishlistEntry`) is 204 when saved, 404 when not saved or the product is unknown; `PUT` (`saveWishlistEntry`) is idempotent 204 (404 unknown product); `DELETE` (`removeWishlistEntry`) is 204 also when not saved.
  - `GET /products/{id}/reviews` (`listProductReviews`, public, opaque `cursor`, newest first) returns `ReviewPage {items: [Review], next_cursor}`. `Review` is `id`, `reviewer_label`, `reviewer_key` (opaque keyed HMAC, stable per reviewer, for device-side hiding), `rating` 1–5, `comment` ≤ 1,000 chars, `created_at`. Never add a user id, email, avatar or full name (NFR-P1).
  - `GET /products/{id}/reviews/mine` (`getMyReview`) returns the caller's `Review` or 404; `PUT` (`putMyReview`) takes `ReviewInput {rating 1–5, comment 1–1,000}`, creates or edits, returns 200 `Review`, 400 `validation_failed` (rating, length or word list), and 503 `unavailable` while `reviews.write_enabled` is off (limit `ratelimit.reviews_per_minute`). `POST /reviews/{id}/report` (`reportReview`) has no body, may repeat, returns 204 (404 unknown review); the review stays visible.
  - Open for story 8-4: the character unit for 1,000, whether a blank comment is trimmed, page size, and whether a user may report their own review. `crates/api/tests/contract_wishlist_reviews.rs` (no database) checks this in the YAML, so stories 8-2 and 8-4 must keep it passing when they remove the markers.
- The shared 429 `RateLimited` response requires an integer `Retry-After` header (seconds) on every operation that declares it, public catalogue reads included (story 4-1). Whether the API itself ever answers 429 on public routes is still open (stories 1-4, 4-4).
- Errors are `application/problem+json` with `Problem` and the closed `ProblemCode` enum (AD-12); a new code is added to the YAML enum and regenerated. Build them with `problem(status, code, title)` in `crates/api/src/lib.rs`; a rejected parameter uses `validation_failed(field, reason)`, which adds `fields: {<field>: <reason>}`.
- Response-schema validation (C-B3): `crates/api/tests/catalogue.rs` has a small OpenAPI 3.0 checker (`check`: `$ref`, `allOf`, `nullable`, `type`, `format`, `enum`, `required`, `properties` with no unknown members, `items`, `additionalProperties`) and validates every response against the schema declared for its status and content type. It ignores `minimum`/`maximum`. Reuse or extend it for new endpoints.
- Not yet done: response schemas still have no value bounds (prices ≥ 0, discount 1–99, rating 0–5, page size). Only the story 3-1 query parameters and `CurrencyRate` have bounds. The `Lang` query parameter repeats the `Language` enum, so a new language needs both edited.

## Catalogue (story 1-4, AD-10, ADR 0035)

| Layer | Path | Holds |
|---|---|---|
| Schema | `migrations/0003_catalogue.sql` | `categories`, `category_translations`, `products`, `product_translations`, `product_images`; generated `tsv` columns with GIN indexes; a CHECK that keeps ratings C-7 (`rating_average` is null exactly when `rating_count` is 0); `original_price_eur_minor > price_eur_minor`; the keyset index |
| Rules | `crates/domain/src/catalogue/` | `Lang` (`en`, `es`), `Cursor` (opaque base64url of the i64 sort key and the 16 id bytes), `discount_percentage`, `rating_average`, `PAGE_SIZE` = 20 |
| SQL | `crates/store/src/catalogue/` | `list_categories`, `category_exists`, `list_products`, `get_product`, `product_images` (owns the five tables) |
| HTTP | `crates/api/src/catalogue/` | `GET /categories`, `GET /products` (`category`, `lang`, `cursor`), `GET /products/{id}` |

- The listing order is `products.sort_order`, then `id`. A top-level `category` also lists its subcategories' products. Categories are two levels deep; a third level is hidden.
- Text falls back per field to English. A row with no English translation is left out without an error, so the seed (story 1-5) must always write the `en` row.
- A discount that rounds to 0% is shown as no discount: `original_price_eur_minor` and `discount_percentage` are both null. `alt_text` is the localised category name or product title.
- Image payloads carry paths only; the client joins them with the CDN base URL.
- The DB timeout helper `bounded` lives in `crates/store/src/lib.rs` and is shared by `catalogue` and `jobs` (C-8).
- Pitfall: the catalogue `.sqlx/` files were written by hand, and the DB-backed catalogue tests have never run against PostgreSQL. Run `cargo sqlx prepare --workspace --check` and the tests with `DATABASE_URL` before building on them.
- Pitfall: the server is behind the contract until story 3-2. `crates/api/src/catalogue/` still answers 400 `category` `required` when `category` is missing, ignores `q`, the filters and `sort`, and orders by `sort_order` instead of the contract's default `newest`. `contract_routes` cannot detect this drift, so story 3-2 must test these parameters at the HTTP surface.
- Known gap: the listing query's OR filters keep it from using `products_category_sort_idx` (a scan of the category tree per page). Revisit with the full seed (FR-58) or the search and sort stories.

## Flags and `GET /config` (story 2-2, AD-15, AD-21, ADR 0040, ADR 0045)

| Layer | Path | Holds |
|---|---|---|
| Schema | `migrations/0004_flags.sql` | `flags(key text PK, value jsonb NOT NULL)`; a key with no row uses its default |
| Rules | `crates/domain/src/flags/`, `crates/domain/src/systems.rs` | the key catalogue (client keys, one server-only `systems.<system>.enabled` per `System` variant, `ratelimit.*`), `validate`, `Flags::from_rows`, the register parser `approved_systems`, `client_switches` |
| SQL | `crates/store/src/flags/` | `load_all`, `set` (owns `flags`) |
| API | `crates/api/src/config/{flags,client}.rs`, `crates/api/build.rs` | `FlagsCache`, `reload_once`, `spawn_reloader` (`RELOAD_INTERVAL` 60 s, started from `main.rs`), the `GET /config` handler |
| Writer | `crates/seed/src/flags/` | `simian-seed flags set` (the only writer) |
| Mapping | `contract/client-integrations.yaml` (repo root) | client key → mobile adapters → `docs/source-register.md` rows (by the `System` column) |

- The API never writes `flags`; `contract_config.rs` searches the API source for the store `set` call and for `UPDATE flags`/`DELETE FROM flags`. No HTTP write path.
- Limits are accepted only in `1..=default` (AD-14) and the effective value is `min(stored, default)`. A bad row in the table falls back to the key's default and logs `flags_invalid`; a failed reload keeps the last snapshot and logs `flags_reload_failed`; a failed load at startup exits with `flags_load_failed`.
- Approval is fail-closed: `build.rs` embeds `docs/source-register.md` and the mapping at build time, and a client key is forced `false` unless every register row of every adapter mapped to it is `Approved`. An owner switch-off always wins. Approving a system needs a rebuild; switching off takes effect at the next reload (≤ 60 s). A key with an empty adapter list (`reviews.write_enabled`) is never forced.
- A new external system needs a `System` variant (its `systems.<name>.enabled` key follows), and a new mobile adapter needs a `contract/client-integrations.yaml` entry; `contract_config.rs` checks that every client key and adapter is mapped.
- Pitfall: `deploy/api/Dockerfile` builds with context `backend/`, so the register and mapping are absent in the image and every external client key is served `false` (deferred to Pacala (DevOps)). `crates/integrations/build.rs` (story 2-3) has the same need: in the image every `OutboundClient` call is refused `outbound_not_approved`. Mapped row names are not yet checked against the register rows.
- Pitfall: the `flags` `.sqlx/` files were written by hand, and the DB-backed flags tests (`crates/api/tests/flags.rs`, `config_flags.rs`, `seed/tests/seed.rs`) have not run against PostgreSQL locally. Run `cargo sqlx prepare --workspace --check` and the tests with `DATABASE_URL` before building on them.

## Outbound HTTP (story 2-3, C-12, C-B6, S-1, S-4, S-8, ADR 0043)

| Piece | Path | Holds |
|---|---|---|
| Client | `crates/integrations/src/http/mod.rs` | `OutboundClient<T: Transport = ReqwestTransport>`, `OutboundRequest`, `Response`, `OutboundError` (`code()`), the `Transport` and `Switches` (impl for `Flags`) traits, `USER_AGENT` (`simian/<version>`) |
| Register | `crates/integrations/build.rs`, `src/http/register.rs` | copies `docs/source-register.md` to `OUT_DIR` (empty if absent, fail-closed); parses `(system, domain, status)` rows; approved = Status starts with `Approved` |
| Policy | `src/http/policy.rs` | one `SystemPolicy {host, subdomains, connect_timeout, request_timeout}` per `System` variant (exhaustive match), `check_url` |
| Retry | `src/http/retry.rs` | `backoff`, `retryable`, `idempotent`, `parse_retry_after` |

- `send` checks, before any network I/O and in every environment: register row `Approved` (`outbound_not_approved`), kill switch `systems.<name>.enabled` on (`outbound_switched_off`), URL `https`, no userinfo, default port, host exactly the pinned host, or a subdomain of the row's domain for image sources and `r2_upload` only (`outbound_host_not_allowed`). Other codes: `outbound_redirect`, `outbound_throttled`, `outbound_blocked`, `outbound_state_unavailable` (story 2-4), `outbound_connect`, `outbound_timeout`, `outbound_transport`. `cdn_public` pins its row's `Domain` exactly.
- Every reqwest client has `redirect::Policy::none()` (a 3xx is `Err(Redirect)`), `no_proxy()`, the fixed `User-Agent` and its variant's finite timeouts. Retries: connection errors, timeouts, 408, 429, 500, 502, 503, 504, only for GET, HEAD, PUT, DELETE, OPTIONS or requests marked idempotent; wait = `max(Retry-After, jitter × min(30 s, 500 ms × 2^(n-1)))`, 4 attempts in total. A `Retry-After` over 60 s returns `Err(Throttled{retry_at})` without another attempt.
- Logs use only the C-9 fields `event`, `system`, `attempt`, `status`, `error_code`, `retry_at`.
- Tests (`src/http/tests.rs`, `qa_tests.rs`; no database) inject the register only from `#[cfg(test)]`, and use a fake transport, a fixed jitter and paused tokio time (T-5). Run `cargo test -p simian-integrations` with and without `--features dev-sources`.
- Lint test `story_2_3_ac5_no_http_client_outside_integrations_http` fails when any `.rs` file or manifest under `crates/` outside `crates/integrations/src/http/` names `reqwest::`, `hyper::client`, `hyper_util::client`, `ureq` or `isahc` (C-B6). A new adapter calls `OutboundClient`; it never builds its own client.
- Feature `dev-sources` (on `simian-integrations`, forwarding to `simian-domain/dev-sources`) adds the dev-only variants `Dummyjson`, `Fakestoreapi`, `LoremPicsum`; without it they do not exist. `System::ALL` is a `&'static [System]`.
- A new external system needs a `System` variant, a `SystemPolicy` arm (host, timeouts) and an `Approved` register row before it can call out.
- TLS is rustls with the `ring` provider (no aws-lc or cmake); the ring provider is deprecated upstream and allowed with `#[allow(deprecated)]`.
- Pitfall: `docs/source-register.md` has no rows yet, so every variant is refused and `story_2_3_ac2_embedded_rows_contain_their_pinned_hosts` checks nothing; nothing yet fails the build when a variant has no row (ADR 0043 §1). The hosts for `openverse`, `burst`, `r2_upload` and the dev sources are unsourced choices; check them against each row when it is drafted.
- Story 2-4 added the per-system hold, throttle events and blocks (`outbound_blocked`, `outbound_state_unavailable`); see "System holds, throttle events and blocks" below. Not done yet: no limiter (ADR 0043 §7); no caller in `api` or `seed` uses the client yet. The `User-Agent` gains the privacy-page URL in story 12-2.

## Jobs runner (story 2-5, AD-7, ADR 0032)

| Layer | Path | Holds |
|---|---|---|
| Rules | `crates/domain/src/jobs/` | `JobKind`, `semantics(kind)` (the only place that knows a kind's delivery semantics), `decide`, `reap`, full-jitter `backoff` (cap 1 h), `POLL_INTERVAL` (30 s), `STUCK_AFTER` (10 min), `THROTTLE_RETENTION` (24 h) |
| SQL | `crates/store/src/jobs/` | `claim_due` (`FOR UPDATE SKIP LOCKED`, claim committed before the handler runs), `delete`, `mark_failed`, `reschedule`, `claim_stuck`, `enqueue` (owns `jobs`) |
| Runner | `crates/api/src/jobs/` | `JobHandler` trait, `Runner{handlers, jitter}`, `run_once`, `reap_once`, `spawn` (started from `main.rs`) |

- Tables `jobs` and `system_throttle_events` come from `migrations/0002_jobs.sql`; `store::systems` owns `system_throttle_events` (C-B2), and the reaper prunes it through `simian_store::systems::prune_throttle_events`.
- A new job kind needs: a `CHECK` value in a new migration, a `JobKind` variant, and a row in `semantics(kind)`. The runner and the reaper must never name a kind's semantics themselves; `crates/api/tests/jobs.rs` checks this (AC-2).
- A kind with no registered handler is treated as `Unavailable`: it stays `pending` and spends no attempt. No real handlers exist yet (stories 7.2 and 9.1 add them).
- Job logs use only the C-9 fields `event`, `job_kind`, `job_id`, `attempt`, `error_code` (events `job_failed`, `job_retry`, `job_stuck`).
- Pitfall: the `.sqlx/` files for the job queries were written by hand, and the DB-backed job tests have never run against PostgreSQL. Run `cargo sqlx prepare --workspace --check` and the tests with `DATABASE_URL` before building on them.
- Known gaps (deferred in the story): the store guards match only `id` and `state='sending'`, so a late update after a reaper reclaim can hit another claim's row; handlers have no timeout, panic supervision or shutdown drain; `failed` rows are never pruned; the `user_id` FK with `ON DELETE CASCADE` is added by the story that creates `users`.

## System holds, throttle events and blocks (story 2-4, AD-19, S-5, ADR 0043)

| Layer | Path | Holds |
|---|---|---|
| Schema | `migrations/0005_systems.sql` | `system_holds(system PK, hold_until, long_hold, announced_at)`, `system_blocks(system PK, since, reason_code CHECK, announced_at)`; `system_throttle_events` is in 0002 |
| Rules | `crates/domain/src/systems.rs`, `crates/domain/src/alerts.rs` | `System::parse`, `BlockReason`, `SystemStatus`, the `SystemState` port (boxed futures), `THROTTLE_WINDOW` 10 min, `THROTTLE_LIMIT` 3, `should_block`, `AlertEvent` names |
| SQL | `crates/store/src/systems/` | owns `system_holds`, `system_blocks` and `system_throttle_events` (C-B2): `record_throttle_event`, `prune_throttle_events`; `PgSystemState` implements the port; `unblock`, `announce_blocks`, `announce_holds` |
| Client | `crates/integrations/src/http/mod.rs` | `OutboundClient::new(switches, state)` reads status on every `send` (uncached, fail closed: `StateUnavailable`); `Blocked`, `Throttled{retry_at}` |
| Announce | `crates/api/src/jobs/mod.rs` | `Runner::announce_once` each poll: `external_system_blocked {system, reason_code}`, `external_system_throttled {system, retry_at}`, once per row |
| Writer | `crates/seed/src/systems/` | `simian-seed systems unblock <system>`: prints `system unblocked <s>` or `system not blocked <s>`; unknown name is `system_unknown`, exit 1 |

- 429/503 upsert the hold to `max(existing, now + max(Retry-After, backoff))`; up to 60 s is waited in line, longer returns `Throttled`. A 429 that outlasts the retries, or any hold over 60 s, is a throttle event; the third in 10 minutes blocks (`throttle_repeated`). A 503 that outlasts the retries returns the response. 403 and 451 block (`http_403`, `http_451`); 401 blocks only on `google_oauth_token` (`credential_rejected`).
- Only `simian-seed systems unblock` clears a block. No automatic unblock, no API path, no switching source, User-Agent, IP or credentials.
- `SeedError::Outbound` for `Blocked`, `NotApproved` or `Throttled` exits 3 and names the system (and `retry_at`). The seed makes no outbound call yet; story 11-1 uses it.
- Alert rules on the two events are story 12-5. The API does not build an `OutboundClient` yet, so nothing there constructs `PgSystemState` (later stories do).
- Pitfall: the `.sqlx/` files for these queries were written by hand. The DB-backed tests (`crates/api/tests/systems.rs`, `qa_systems.rs`, `qa_systems_logs.rs`, `crates/seed/tests/systems.rs`) passed once against a local `postgres:16`, and every query compiled online, but `cargo sqlx prepare --workspace --check` has not run. Run it before changing these queries.
- Known gaps (story 2-4): when writing a block fails, the error is logged and only that call is refused; throttle events stay after an unblock; an unknown stored `reason_code` is read as `http_403`; `simian-seed` does not print the alert events itself yet (ADR 0043 §9).
