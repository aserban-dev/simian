---
name: 'simian'
type: architecture-spine
purpose: build-substrate
altitude: initiative
paradigm: 'Contract-first client–server: offline-first Flutter client (feature-first, layered) + Rust modular monolith (hexagonal: http → domain ← adapters) on Azure Container Apps'
scope: 'The whole simian product v1: mobile app, backend API and seed/admin CLI, data, infrastructure and operations'
status: final
created: '2026-12-05'
updated: '2026-12-05'
author: Loredan (Architect)
run: '20261205-190841-full, stage architecture, step architect, round 3'
binds: [FR-1..FR-67, NFR-PF1..PF4, NFR-A1..A4, NFR-S1..S6, NFR-P1..P7, NFR-R1..R3, NFR-C1..C2, NFR-M1..M2, NFR-L1]
sources:
  - _bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/prd.md
  - _bmad-output/planning-artifacts/prds/prd-simian-2026-12-05/addendum.md
  - _bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/EXPERIENCE.md
  - _bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/DESIGN.md
  - docs/initial-spec.md (v0.5)
companions:
  - docs/adr/0027 … 0044 (each AD cites its ADR)
---

# Architecture Spine — simian

## Design Paradigm

Contract-first client–server. One OpenAPI document is the only shared shape between the two halves (AD-3).

- **Backend:** a Rust modular monolith in one Cargo workspace, hexagonal. `api` (HTTP adapters: axum handlers, middleware) → `domain` (pure rules and use-case services, ports as traits) ← `store` (sqlx PostgreSQL adapters) and `integrations` (Firebase, FCM, Geocoding, R2 adapters behind the shared outbound client). `simian-seed` is a second binary over the same `domain` + `store`.
- **Mobile:** a Flutter app, offline-first, feature-first and layered: `features/<f>/{data,domain,ui}` over `core/`. Riverpod holds state; Drift (SQLite) is the device store; `go_router` owns navigation and deep links.
- **Time-derived state:** anything that changes over time (order stage, parcel position) is a pure function of stored timestamps and `now` (AD-8). It is never a stored, mutated status.

```mermaid
flowchart LR
  subgraph mobile["mobile/ (Flutter)"]
    UI["features/*/ui"] --> FD["features/*/domain"]
    UI --> FDATA["features/*/data"]
    FDATA --> FD
    FDATA --> CORE["core/ (api client, currency, stage, store, config, adaptive ui)"]
    FD --> CORE
  end
  subgraph backend["backend/ (Cargo workspace)"]
    API["crates/api"] --> DOM["crates/domain"]
    STORE["crates/store"] --> DOM
    INT["crates/integrations"] --> DOM
    API --> STORE
    API --> INT
    SEED["crates/seed (simian-seed)"] --> DOM
    SEED --> STORE
    SEED --> INT
  end
  CORE -. "HTTPS, OpenAPI contract" .-> API
```

Arrows are the only allowed dependency directions. `domain` depends on no other workspace crate and does no I/O. `api` never depends on `seed`. A mobile feature never imports another feature's `data` or `ui`; it shares through `core/`.

## Invariants & Rules

### AD-1 — Stack and repository layout [ADOPTED] (ADR 0027)

- **Binds:** all
- **Prevents:** a second language, framework or top-level layout appearing in one part.
- **Rule:** Mobile is Flutter (stable channel) with flavors `ios`/`android` × `dev`/`prod` (`dev` points at a local backend). Backend and `simian-seed` are Rust stable in one Cargo workspace (axum, tokio, sqlx, tracing). Data is PostgreSQL. Infrastructure is Terraform (Azure) plus Ansible (day 2). Top level is `mobile/`, `backend/`, `terraform/`, `ansible/`, each with its own `CLAUDE.md`, plus `web/` (static public pages, plain HTML and CSS, documented in `web/README.md`; added by story 9-4).

### AD-2 — Backend is a hexagonal modular monolith (ADR 0028)

- **Binds:** backend, FR-57.AC-1
- **Prevents:** SQL or HTTP calls inside domain rules; the API gaining a seeding path; two modules owning one table.
- **Rule:** Crates and directions as in the diagram above. Each table has exactly one owning `store` module (catalogue, reviews, users, addresses, wishlist, orders, devices, jobs, flags, and `systems` for `system_blocks`, `system_holds` and `system_throttle_events`). Other modules reach it only through that module's functions. Business rules (pricing, stage times, warehouse choice, review validation, rate conversion) are pure functions in `domain` with unit tests.

### AD-3 — `backend/openapi/simian.yaml` is the contract (ADR 0029)

- **Binds:** every endpoint, the mobile API client, C-3, NFR-M1
- **Prevents:** server and client disagreeing on a payload.
- **Rule:** The YAML is hand-written OpenAPI 3.0.3 and is the single source; change it first. The Dart client in `mobile/packages/simian_api/` is generated from it (`openapi-generator`, `dart-dio`, pinned version) and never edited by hand. The server is checked, not generated, by two tests. A route test asserts that the YAML's path/method set equals the axum router's. Integration tests validate every response body against the YAML schema (`openapiv3` + `jsonschema`). The scaffold story proves that nullable and enum fields round-trip in Dart. Errors are `application/problem+json` (RFC 9457) with a stable machine `code` (AD-12).

### AD-4 — Money is integer minor units in EUR; one conversion rule, two hosts, shared vectors (ADR 0030)

- **Binds:** FR-12, FR-15.AC-1, FR-20.AC-2, FR-21.AC-7/8, FR-24.AC-3, FR-30, FR-31, FR-47.AC-2
- **Prevents:** the client's displayed total and the server's computed total disagreeing (FR-21.AC-8 would then reject every order); floats in money; rates scattered across code.
- **Rule:** Prices are stored and sent as `i64` EUR cents (`*_eur_minor`). Rates are integer parts-per-million, owned by `domain::currency` (phase 1: constants) and served by public `GET /currencies`. Conversion is per unit: `round_half_away_from_zero(eur_minor × rate_ppm / 1_000_000)` to the target minor unit; a line is converted unit × quantity; a total is the sum of converted lines. Exactly one module per side performs it: `domain::currency` (Rust) and `core/currency` (Dart). Both run the same test vectors in `backend/openapi/currency-vectors.json`. A lint test on each side fails if any other module multiplies by a rate. Price filters convert display bounds to EUR with the inverse rule, widening (floor min, ceil max), then re-filter on display price. Tip prices never touch either module.

### AD-5 — Identity: Firebase ID tokens only, deletion marker before provisioning (ADR 0031)

- **Binds:** FR-2.AC-3, FR-5, FR-8, FR-10, NFR-S4
- **Prevents:** a deleted user being re-provisioned by a stale token; two user rows per UID; a second session-token scheme.
- **Rule:** One axum extractor `AuthUser` does the following in order:
  1. Verify RS256 against Google's JWKS (cached per `Cache-Control`), `iss = https://securetoken.google.com/<project_id>`, `aud = <project_id>`, a non-empty `sub`, `exp` and `iat`. The project id comes from per-environment config.
  2. Compute `marker = HMAC-SHA-256(marker_key, uid)`.
  3. In one transaction holding `pg_advisory_xact_lock` on the marker: reject 401 if a row in `deletion_markers` matches, otherwise `INSERT … ON CONFLICT (firebase_uid) DO NOTHING` and load the user.

  `DELETE /me` takes the same advisory lock, so a request that is provisioning the user cannot re-create the row around a deletion. Handlers receive `AuthUser` and use its `user_id` in every user-scoped query; a user-scoped query without a `user_id` predicate is a review blocker. Not-owned resources return 404.

### AD-6 — Account deletion is one transaction plus durable jobs (ADR 0031)

- **Binds:** FR-10, SM-5, NFR-P5
- **Prevents:** partial deletion; deletion blocked by a third-party outage; the raw UID outliving its need.
- **Rule:** `DELETE /me` runs in one transaction:
  1. Delete every user-owned row, including the user's `jobs`, through FK `ON DELETE CASCADE` from `users`.
  2. Recompute the ratings of affected products (AD-18).
  3. Insert the deletion marker.
  4. Insert a `firebase_delete_user` job with no `user_id`.

  Sign in with Apple revocation happens on the device before `DELETE /me` is called (AD-20); the server holds no Apple token and queues no Apple job. The `firebase_delete_user` payload is the only place the raw UID survives. The Firebase deletion and marker-expiry jobs are at-least-once and retried until they succeed (AD-7). Each job row is deleted when it succeeds, and the marker expires 1 hour after the Firebase deletion succeeds.

### AD-7 — One in-process job runner on a PostgreSQL `jobs` table (ADR 0032)

- **Binds:** FR-10.AC-10, FR-37, FR-25.AC-4
- **Prevents:** a second scheduler technology; duplicate notifications; a crash ending a deletion retry; stage progression becoming a job.
- **Rule:** All deferred outbound work (delivery notifications, Firebase user deletion, marker expiry) is a row in `jobs(kind, run_at, payload, attempts, state, claimed_at)`, written in the same transaction as its cause. The API process polls every 30 s with `FOR UPDATE SKIP LOCKED`, claims (`state=sending`), commits, calls the integration, then records the result. Each kind declares its delivery semantics in one place, `domain::jobs::semantics(kind)`, which both the runner and the reaper read:
  - **At most once:** only `push_stage` (FR-37.AC-2). On failure it is marked `failed` and never re-sent. The reaper marks it `failed` if it is still `sending` after 10 minutes.
  - **At least once, until success:** `firebase_delete_user` and `marker_expire`. On failure, and when the reaper finds one still `sending` after 10 minutes, the job goes back to `pending` with exponential backoff and full jitter (cap 1 h, or the outbound client's `retry_at`). There is no attempt cap. These handlers are idempotent: `USER_NOT_FOUND` from Identity Toolkit counts as success.
  - A job whose system is switched off, held or blocked (AD-16, AD-19) goes back to `pending` without spending an attempt; a held one at `retry_at`.

  The reaper logs `job_stuck` in both cases. Jobs tied to a user carry `user_id` with `ON DELETE CASCADE`. A `firebase_delete_user` job still pending after 24 h logs `firebase_deletion_overdue` once a day, and an alert rule mails the owner. `POST /orders` writes three `push_stage` jobs at `shipped_at`, `out_for_delivery_at` and `delivered_at`. The sender reads the user's preference and devices at send time. Jobs never change order data.

### AD-8 — Order stage and parcel position are derived, never stored (ADR 0033)

- **Binds:** FR-24–FR-28, FR-37, NFR-M2
- **Prevents:** a stored status drifting from the timestamps; server-side parcel state.
- **Rule:** `POST /orders` sets all four stage timestamps once, from `domain::delivery::plan(order_id, created_at)` (deterministic, 2–5 days). The warehouse comes from `order_id`. Stage = `stage_at(timestamps, now)` and position = `position_at(origin, destination, shipped_at, delivered_at, now)`, as pure functions in `mobile/lib/core/delivery/` (Dart names `stageAt`, `positionAt`, plus `formatDeliveryWindow`; story 6-1). Orders snapshot line title, unit price, image path, address text and coordinates.

### AD-9 — Order creation is idempotent and server-priced (ADR 0034)

- **Binds:** FR-21.AC-3/5/7/8, FR-22, FR-24
- **Prevents:** duplicate orders on retry; client-trusted prices.
- **Rule:** `POST /orders` requires an `Idempotency-Key` UUID header. `UNIQUE(user_id, idempotency_key)`; a replay returns the original order with 200. The body carries `currency` and `displayed_total_minor` in that currency. The server prices every line from the catalogue and converts it with its current rates through AD-4. If its total in `currency` ≠ `displayed_total_minor`, it returns 409 `price_changed` with the new lines and creates nothing. The order persists `currency`, `rate_ppm`, each line's `unit_price_eur_minor` and `unit_price_display_minor`, and `total_display_minor`. Order screens show the stored display amounts, never a re-conversion. The play-card id `decline` returns 402 `card_declined` and creates nothing. Only `play_card_id` is stored.

### AD-10 — Catalogue: per-language translation rows, PostgreSQL FTS, keyset pagination (ADR 0035)

- **Binds:** FR-11–FR-16, FR-29.AC-4, NFR-PF1, NFR-PF3
- **Prevents:** duplicates or gaps across pages; per-language columns multiplying; an external search service.
- **Rule:** Localised text lives in `*_translations(entity_id, lang, …)` with a generated `tsvector` column using the language's text-search config, plus GIN indexes. The English row always exists and is the per-field fallback. Every list endpoint uses an opaque cursor that encodes (sort key, id), with `id` as the final tie-break. There is no offset pagination. Images are R2 paths only; the client joins them with the configured CDN base URL.

### AD-11 — Mobile: offline-first Drift store with cache-then-network (ADR 0036)

- **Binds:** FR-9, FR-19–FR-20, FR-26.AC-3, FR-40, FR-41, FR-45, FR-50, NFR-A*, NFR-L1
- **Prevents:** each feature inventing its own cache, clearing rule or navigation.
- **Rule:** One Drift database with two scopes. `catalogue` holds categories, products, rates and config, keeps a TTL and survives sign-out. `user` holds cart, orders, addresses, wishlist and profile, and is wiped only by `UserSession`. `UserSession.signOut()` first unregisters the push token (`POST /me/devices/unregister` with the token in the JSON body, never in the URL; best effort), then clears. The user scope is also cleared after deletion, and on a 401 `unauthenticated` that persists after one forced ID-token refresh. A 401 `integrity_required` never clears anything: it refreshes the App Check token and retries once (FR-54.AC-3). Hidden reviewers (FR-17.AC-9) and the device's language and currency live in the `catalogue` scope. Notification taps (`getInitialMessage`, `onMessageOpenedApp`) are handled only by `core/push`, which hands them to `go_router`. Repositories expose streams: emit cache, fetch, upsert. The cart is local-only. Checkout, tips, review submit and address save are online-only and never queued. The purchase listener starts in `main()` before `runApp`. Deep links go only through `go_router`. Strings live only in ARB files. Adaptive widgets in `core/ui/adaptive` choose Cupertino or Material.

### AD-12 — Errors are coded problems, mapped to localised copy on the device (ADR 0037)

- **Binds:** FR-42, FR-55.AC-1, C-7
- **Prevents:** server text reaching users; each screen mapping errors differently.
- **Rule:** The API returns problem+json `{type, title, status, code}`. The `code` set (`unauthenticated`, `not_found`, `validation_failed`, `price_changed`, `card_declined`, `geocode_no_match`, `rate_limited`, `integrity_required`, `unavailable`, `internal`) is an enum in the contract. The client maps `code` + transport failure (`offline`, `unreachable`) to ARB strings in one `core/errors` mapper. Unknown codes map to the generic retry message.

### AD-13 — App integrity through Firebase App Check (ADR 0038)

- **Binds:** FR-54, NFR-S5, OQ-3
- **Prevents:** two attestation paths; public browsing breaking on devices that cannot attest.
- **Rule:** The client uses Firebase App Check with the App Attest (iOS) and Play Integrity (Android) providers, and the debug provider only in `dev`. The token TTL is 1 h. An axum layer verifies `X-Firebase-AppCheck` on every non-public endpoint: RS256 against `https://firebaseappcheck.googleapis.com/v1/jwks`, `iss = https://firebaseappcheck.googleapis.com/<project_number>`, an `aud` array that contains `projects/<project_number>`, and `sub` in the configured app-id list. The values are per environment. While `integrity.enabled` is on (AD-15), the layer returns 401 `integrity_required` when missing or invalid. Public reads are not gated. Single-use write tokens are deferred to v2.

### AD-14 — Rate limits: per user in process, per IP at the Cloudflare edge (ADR 0039)

- **Binds:** FR-55, FR-56, NFR-C1
- **Prevents:** limits enforced in two places for the same traffic; IPs reaching the API's logs.
- **Rule:** Authenticated routes use an in-memory token bucket (`governor`) keyed by user (the verified Firebase uid, checked before any database work): 120 requests/min, burst 30 on every authenticated call; `POST /orders`, and the review writes `PUT /products/{id}/reviews/mine` and `POST /reviews/{id}/report`, also take from a 10/min bucket (story 4-4). They answer 429 `rate_limited` with `Retry-After`. Values come from config (AD-15). Public routes are limited only at the Cloudflare proxy in front of the API hostname: one rate-limit rule, 300 requests per 10 s per IP. The Container Apps ingress accepts only Cloudflare IP ranges. The API also rejects any request without the `X-Origin-Auth` secret header that a Cloudflare request rule injects (the secret is in Key Vault and the Cloudflare config), so other Cloudflare tenants cannot bypass the rule. R2 is served through a custom domain, never `r2.dev`.

### AD-15 — Kill switches and limits live in a `flags` table served by `GET /config` (ADR 0040)

- **Binds:** FR-4.AC-5, NFR-S6, S-8, I-9
- **Prevents:** a remote-config SaaS; switches that need a deploy; client and server disagreeing on what is off.
- **Rule:** `flags(key, value jsonb)` is changed only by `simian-seed flags set`. The API reloads it every 60 s. There are two key families, each complete by construction (ADR 0040):
  - **Server:** one `systems.<system>.enabled` per backend `System` variant (AD-16), read by `OutboundClient` before every call. A test fails if a variant has no key.
  - **Client:** one key per mobile adapter: `auth.enabled`, `auth.providers.{google,facebook,apple}`, `maps.enabled`, `push.enabled`, `tips.enabled`, `reviews.write_enabled`, `images.enabled` and `integrity.enabled`. A test fails if an adapter has no key. A key only switches an adapter whose register rows are `Approved` (AD-21); `GET /config` forces the key `false` otherwise. `auth.enabled` off runs the app as a guest with no Firebase Auth call or token refresh, keeping the `user` scope.

  The public `GET /config` returns the client family. `integrity.enabled` is one key for both sides: when it is off, the app makes no App Check call and the server's App Check layer stops enforcing. The client caches `/config` in the `catalogue` scope (5 min TTL) and, with nothing cached, uses the defaults compiled into the flavor. The server enforces its own switches whatever the client does. A switched-off integration degrades only its feature: 503 `unavailable` for a request that needs it, and jobs wait as pending. Limit keys (`ratelimit.*`, `systems.<system>.rate`) can only lower limits.

### AD-16 — One shared outbound HTTP client enforces approval, host, timeouts and backoff (ADR 0040, ADR 0043)

- **Binds:** C-5, C-8, C-12, S-1, S-3, S-4, S-8, FR-60.AC-5, FR-61.AC-3
- **Prevents:** adapters opening their own connections; calls to a system that is not `Approved`, in any environment; calls to a host other than the approved one; unbounded waits; ignoring `Retry-After`.
- **Rule:** `integrations::http::OutboundClient` (reqwest) is the only HTTP client constructor in the backend and `simian-seed` (a lint test enforces it). Each call names a `System` variant. Each variant names exactly one `docs/source-register.md` row, and so one domain. The variants are `firebase_jwks` (`www.googleapis.com`), `appcheck_jwks` (`firebaseappcheck.googleapis.com`), `google_oauth_token` (`oauth2.googleapis.com`), `identity_toolkit` (`identitytoolkit.googleapis.com`), `fcm` (`fcm.googleapis.com`), `geocoding` (`maps.googleapis.com`), `r2_upload` (the account's `r2.cloudflarestorage.com`), `cdn_public` (the public R2 custom domain, used by `simian-seed verify`, FR-61.AC-4), one per public image source (`pixabay`, `openverse`, `pexels` only after OD-3, `burst` for manual banners), and the dev-only `dummyjson`, `fakestoreapi` and `lorem_picsum`, compiled only under the `dev-sources` cargo feature that public builds never enable (a CI check). Openverse results hosted outside every `Approved` image-source domain are skipped without a request and listed in the seed report. Before any I/O the client:
  1. **Checks approval.** It refuses a variant whose register row is missing or not `Approved`. The row comes from a table that `build.rs` embeds from the register, and the check runs in every environment.
  2. **Checks the switch, block and hold.** It refuses a variant whose `systems.<system>.enabled` is off (AD-15), that is blocked (AD-19), or that is held: `now < system_holds.hold_until` (returns `Throttled { retry_at }`). Block and hold are read from the database on every call, uncached.
  3. **Checks the host.** Each variant pins its host in code, and a build test checks that the host lies within its row's `Domain`. The register drops `www.`, so `firebase_jwks` pins `www.googleapis.com` under the row `googleapis.com`. The client refuses any URL that is not `https` on exactly the pinned host. Image sources and `r2_upload` are the exception: they allow subdomains of their row's domain. Redirects are never followed, no proxy is used, and the `User-Agent` is fixed and honest.

  Every variant has a required, finite connect and request timeout (`Duration`, not `Option`). Retries cover connection errors, 408, 429 and 5xx, for idempotent requests only. They use exponential backoff with full jitter (base 500 ms, cap 30 s, 4 attempts). On 429 or 503 `Retry-After` is always honoured: the wait is the larger of `Retry-After` and the backoff. **Per-system hold:** every 429 or 503, on any request (idempotent or not; job, request path or seed), upserts `system_holds(system, hold_until)` to `max(hold_until, now + max(Retry-After, backoff))`, so no replica, job, request-path call (geocoding, JWKS) or seed run calls the system before it expires. Holds up to 60 s are waited in line by the call that got them; longer ones return `Throttled { retry_at }` at once. On `Throttled`, jobs go back to `pending` at `retry_at`; request-path features degrade as when switched off (address saves without coordinates; otherwise 503 `unavailable` with `Retry-After`; JWKS keeps its cached keys while their `Cache-Control` lifetime lasts); `simian-seed` aborts with exit code 3 (AD-19). Rate and concurrency limits per variant come from the register `Limits`. Every image URL in the manual-override CSV must match an `Approved` image-source host, or the seed fails before any network call. The client logs only C-9 fields, never URLs, headers or bodies. Mobile provider SDKs are gated the same way by AD-21.

### AD-17 — Hosting: one `prod` environment on the shared Creative Sounds resources (ADR 0048, supersedes ADR 0041)

- **Binds:** FR-65, FR-66, FR-67, NFR-R2, NFR-C1, I-3, I-6, I-10
- **Prevents:** hand-made resources; Simian changing or destroying Creative Sounds resources; mutable image tags.
- **Rule:** See Structural Seed (deployment). One environment, `prod`, in `cs-dev-rg` (`westeurope`), on the shared Creative Sounds resources, which are `data` sources only. Simian owns: the database `simian` on PostgreSQL Flexible Server 16 `csdevpg` (private endpoint, TLS), the container app `simian-api` in `cs-dev-cae` (`api_replicas`, default 1, min = max), its identity `simian-api-id` (AcrPull on `creativesoundsacr`, Key Vault Secrets User per `simian-*` secret in `creativesounds-dev-kv`) and those secrets, whose values Ansible writes over the owner's VPN. Images go to `creativesoundsacr` as `simian/api`, tagged with the git SHA and deployed by digest. Built-in PITR is 7 days; Ansible `pg_dump` backups are kept 30 days. Probes: `/healthz` (liveness) and `/readyz` (DB ping). Log Analytics and alert rules exist behind `enable_log_analytics = false` and are not deployed yet. Terraform state is the container `simian-tfstate` in `creativesoundstfstate`, key `prod.tfstate`, with blob lease locking. The backend uses no PostgreSQL feature newer than 16.

### AD-18 — Reviews, ratings and device tokens have one shape and one writer each (ADR 0042)

- **Binds:** FR-10.AC-2, FR-17, FR-36, FR-37, FR-59
- **Prevents:** three code paths computing ratings differently; seeded and user reviews needing different shapes; a shared phone receiving another user's parcel notifications.
- **Rule:** The tables are:
  - `reviews(id, product_id, user_id NULL, reviewer_label, rating, comment, created_at, hidden_at NULL)`. `user_id` is NULL for seeded reviews. `reviewer_label` ("Ana P.", "Simian shopper", or a generated seed name) is snapshotted at write time. The public payload carries `reviewer_key` (HMAC of `user_id`, or of the seed label) for FR-17.AC-9 hiding, never a user id.
  - `review_reports(review_id, user_id, created_at)`.
  - `review_blocks(user_id)`.

  Products' `rating_average` and `rating_count` change only through `store::reviews::recompute_rating(tx, product_id)`. It counts visible reviews by non-blocked users, and every path calls it: submit, edit, CLI remove, CLI block and account deletion. `devices.token` is `UNIQUE`; registering a token that already exists reassigns it to the caller.

### AD-19 — An external block or persistent throttle stops the system and alerts the owner (ADR 0043)

- **Binds:** S-5, C-8, FR-61, NFR-R*
- **Prevents:** retrying against a provider that has blocked us; working around a block; a seed run that half-completes silently.
- **Rule:** `OutboundClient` moves a system to `blocked` in any of three cases:
  - it gets 403 or 451 from any call (no history of earlier success is needed, so a source that refuses from its first call, including an image fetch, is blocked);
  - it gets 401 from a credential exchange;
  - it records a third throttle event for the system within 10 minutes. A throttle event is a 429 that outlasts all retries, or a hold longer than 60 s (AD-16). Events are rows in `system_throttle_events(system, at)`, so the count spans every replica and `simian-seed` run; the job runner prunes rows older than 24 h.

  `blocked` is a row in `system_blocks(system, since, reason_code, announced_at)`, read on every call (uncached, with the hold) by the API and `simian-seed`. A blocked system is refused without I/O, and its feature degrades exactly as when its switch is off (AD-15). Owner alerts are driven by the database, so a block or hold set by `simian-seed` outside Azure is flagged too: on every poll the job runner logs `external_system_blocked {system, reason_code}` for each unannounced block (then sets `announced_at`) and `external_system_throttled {system, retry_at}` once per hold longer than 60 s, and Log Analytics alert rules on both mail the owner (ADR 0041 lists every alert rule; a test ties them to the backend's `alerts` event enum). Only the owner clears a block, with `simian-seed systems unblock <system>`. There is no automatic unblock, no switch to another source and no change of IP, User-Agent or credentials to get around a block. A `simian-seed` run that hits `Blocked`, `NotApproved` or `Throttled` aborts with exit code 3, names the system (and `retry_at`) and prints the event. Jobs for a blocked system wait as pending (AD-7).

### AD-20 — Sign in with Apple is iOS-only and is revoked on the device through Firebase (ADR 0031; ADR 0044 rejected)

- **Binds:** FR-4.AC-1, FR-4.AC-2, FR-10.AC-7, NFR-P1
- **Prevents:** Apple tokens or Apple credentials on the server; a second sign-in path (web flow) for Apple; an Apple callback endpoint.
- **Rule:** Owner decision, 2026-12-05.
  - **Sign-in.** Sign in with Apple is offered on iOS only, through the native flow; Android offers Google and Facebook only. The app signs in to Firebase with the Apple credential; Firebase issues the ID token (AD-5). The backend never receives, exchanges or stores an Apple token or code, and has no Apple endpoint or `System` variant.
  - **Revocation.** On the deletion confirmation, an Apple user re-authenticates with Apple (native), and the app passes the fresh authorization code to FlutterFire `revokeTokenWithAuthorizationCode`, up to 3 attempts. It then always calls `DELETE /me` (AD-6). Revocation never blocks deletion; a failure is logged on the device without personal data.

### AD-21 — Every mobile provider SDK is gated on an `Approved` register row, in code (ADR 0045)

- **Binds:** S-1, S-8, FR-4.AC-4, FR-4.AC-5, NFR-P6, NFR-S6
- **Prevents:** a `/config` key, a compiled flavor default or SDK auto-start contacting a system whose register row is not `Approved`; the Facebook SDK logging app events or collecting the advertiser ID.
- **Rule:**
  - `mobile/tool/gen_approvals.dart` generates the committed `core/integrations/approvals.g.dart` from `docs/source-register.md`; CI fails when it is stale.
  - Each adapter in `core/integrations/` (`firebase_core`, `auth`, `auth_google`, `auth_facebook`, `auth_apple`, `push`, `integrity`, `maps`, `tips_apple`, `tips_google`, `images`) names the register rows it contacts; Firebase-based adapters also name the `firebase_core` rows. `contract/client-integrations.yaml` maps each adapter and its `/config` key to those rows, and both the app and the API generate from it. A test fails when an adapter has no row or key.
  - `IntegrationGate.enabled(adapter)` = every named row `Approved` **and** the key (or compiled default) on. Approval is checked first and nothing overrides it. A disabled adapter is never initialised and makes no plugin or network call; its feature degrades as when its key is off. A test fails when a compiled default is `true` for an unapproved adapter.
  - No SDK starts itself: `Firebase.initializeApp` runs only in the `firebase_core` adapter; Android removes `FirebaseInitProvider` from the merged manifest; Messaging auto-init is off; Facebook `AutoInitEnabled`, `AutoLogAppEventsEnabled` and `AdvertiserIDCollectionEnabled` are `false` and the SDK is initialised only by `auth_facebook`; the image loader fetches only the `cdn_public` host. A build test checks each flavor's merged manifest and `Info.plist`.

## Consistency Conventions

| Concern | Convention |
| --- | --- |
| Naming | Rust `snake_case` modules; Dart files `snake_case.dart`, feature folders singular (`order`, `catalogue`). DB tables plural `snake_case`; FK `<entity>_id`. JSON fields `snake_case`. Job kinds `snake_case` verbs (`push_stage`). |
| IDs | Server ids UUID v7 (`uuid` crate), sent as strings. Product ids are deterministic UUID v5 from the seed key (FR-58.AC-5). Order numbers shown to users: `SIM-` + 8 Crockford base32 chars derived from the id. |
| Time | Stored `timestamptz` UTC; JSON RFC 3339 with `Z`. The client formats in the device time zone only at the UI edge. |
| Money | AD-4: `*_eur_minor: i64` on the wire; display strings only on the client. |
| Errors | AD-12 problem+json; never a 200 with an error body. |
| Missing values (C-7) | Absent = JSON `null` / `Option` / Dart nullable, never `0`, `""` or `-1`. A product with `rating_count = 0` has `rating_average: null` and shows "No ratings yet". |
| Auth headers | `Authorization: Bearer <Firebase ID token>`, `X-Firebase-AppCheck: <token>`, `Idempotency-Key` on `POST /orders`. |
| Config | Backend: env vars (`SIMIAN_*`) for bootstrap, Key Vault–backed secrets, `flags` table for switches. Mobile: `--dart-define-from-file=config/<env>.json` per flavor; nothing env-specific in code. |
| Logging (C-9) | `tracing` JSON to stdout. Allowlisted fields only: `ts`, `level`, `target`, `event`, `request_id`, `route` (the axum `MatchedPath` template, never the raw path or query), `method`, `status`, `duration_ms`, `system`, `attempt`, `error_code`, `job_kind`, `job_id`, `reason_code`, `retry_at`. Never user ids, emails, tokens, codes, URLs, headers or bodies. Proposed as the C-9 text (owner review). |
| State mutation (mobile) | Only repositories write Drift; UI reads providers. Only `UserSession` signs in, signs out or clears. |
| Migrations | `backend/migrations/` sqlx, forward-only, numbered. The API runs pending migrations at startup under an advisory lock. Seeding is never a migration. |

## Stack

Versions are bound at scaffold time: the newest stable release then, pinned by `Cargo.lock`, `pubspec.lock`, `.terraform.lock.hcl` and the Ansible collection `requirements.yml`. They were not web-verified in this run (no web access); the scaffold story verifies them.

| Name | Version |
| --- | --- |
| Flutter / Dart | stable channel at scaffold (Dart ≥ 3.x), pinned in `mobile/.fvmrc` |
| Riverpod, go_router, Drift, cached_network_image, in_app_purchase, google_maps_flutter | latest stable at scaffold, `pubspec.lock` |
| FlutterFire: firebase_core, firebase_auth, firebase_messaging, firebase_app_check | latest stable at scaffold |
| Rust | stable, pinned in `backend/rust-toolchain.toml` |
| axum, tokio, sqlx (postgres, rustls), jsonwebtoken, reqwest (rustls), tracing, governor, openapiv3, jsonschema | latest stable at scaffold, `Cargo.lock` |
| openapi-generator (dart-dio) | `openapi-generator-cli` 7.17.0, pinned with its sha256 in `mobile/packages/simian_api/tool/generate.sh` (story 1-3) |
| PostgreSQL | Azure Flexible Server major 17 |
| Terraform / azurerm provider | ≥ 1.9 / 4.x, `.terraform.lock.hcl` |
| Ansible | ansible-core current, `azure.azcollection`, `community.postgresql` |

## Structural Seed

```text
mobile/
  lib/main.dart            # flavor bootstrap, purchase listener, Firebase init
  lib/core/                # api (wraps generated client), auth/UserSession, currency, delivery, store (Drift), config, errors, integrations, ui/adaptive, l10n
  lib/features/            # catalogue, search, product, review, cart, checkout, order, profile, address, wishlist, tip, settings, onboarding_prompt
  packages/simian_api/     # generated from backend/openapi/simian.yaml (never edited)
  config/{dev,staging,prod}.json
backend/
  openapi/simian.yaml, currency-vectors.json
  crates/{domain,store,integrations,api,seed}
  migrations/
  data/                    # brand blocklist, objectionable words, category→query map, overrides CSV
terraform/
  bootstrap/               # simian-tfstate container + GitHub OIDC identities (owner applies once)
  modules/{api,database,keyvault,observability,edge}
  envs/prod/               # the only environment; shared Creative Sounds resources are data sources
ansible/
  inventories/prod/  playbooks/  roles/
web/                       # static public pages (story 9-4): privacy, delete-account, support, index, styles.css, tests/ (stdlib unittest); no build step; hosted by story 12-2
```

```mermaid
erDiagram
  users ||--o{ addresses : has
  users ||--o{ orders : places
  users ||--o{ wishlist_items : saves
  users ||--o{ reviews : writes
  users ||--o{ devices : registers
  orders ||--|{ order_items : contains
  products ||--o{ order_items : "snapshotted by"
  categories ||--o{ categories : parent
  categories ||--o{ products : holds
  products ||--o{ product_images : has
  products ||--o{ product_translations : "text per lang"
  products ||--o{ reviews : receives
  reviews ||--o{ review_reports : "reported by"
  deletion_markers
  jobs
  flags
```

```mermaid
flowchart TB
  App["Flutter app (iOS/Android)"] -->|HTTPS| CF["Cloudflare proxy: TLS, rate-limit rule"]
  CF -->|HTTPS, Cloudflare IPs only| CA["Container App: simian-api (1 replica) + job runner"]
  CA --> PG[("Database simian on shared csdevpg (private endpoint)")]
  CA --> KV["simian-* secrets in shared Key Vault (managed identity)"]
  CA -.->|deferred, flag off| LA["Log Analytics + alert rules -> owner email"]
  CA -->|OutboundClient| EXT["Google JWKS + OAuth, Identity Toolkit, FCM, Geocoding"]
  App --> R2["Cloudflare R2 public bucket (images)"]
  App --> SDKs["Firebase Auth/App Check, Maps SDK, StoreKit / Play Billing"]
  GH["GitHub Actions (OIDC)"] -->|push image| ACR["shared creativesoundsacr (simian/api)"] --> CA
  Seed["simian-seed (owner / CI)"] --> PG
  Seed -->|OutboundClient| R2
  Seed -->|OutboundClient| IMG["Approved image sources"]
  Ansible["Ansible (owner, over VPN)"] -->|Azure APIs + PostgreSQL| PG
  Ansible --> KV
```

Environments: Azure has one, `prod`, on the shared Creative Sounds resources (ADR 0048). The mobile `dev` configuration points at a local backend with its own Firebase project, Maps key and R2 bucket; `prod` has its own. Tip product ids are the same everywhere (spec §21.3). Deploys run from GitHub Actions after a merge to `main`, to `prod` behind a manual environment approval (I-7).

## Capability → Architecture Map

| Capability / Area | Lives in | Governed by |
| --- | --- | --- |
| Guest access, account prompt, resume action (FR-1–FR-7) | `mobile/features/onboarding_prompt`, `core/auth` | AD-5, AD-11 |
| Token validation, deletion, Apple revocation (FR-8–FR-10) | `api` extractor, `domain::account`, jobs, `features/profile` (on-device Apple revocation via `auth_apple`) | AD-5, AD-6, AD-7, AD-20 |
| Catalogue, search, filters, sort, reviews (FR-11–FR-17) | `store::catalogue`, `store::reviews`, `features/catalogue,search,product,review` | AD-10, AD-4, AD-12, AD-18 |
| Images (FR-18–FR-19, FR-60–FR-62) | R2 paths, `cached_network_image`, `seed::images` | AD-10, AD-16 |
| Cart and checkout (FR-20–FR-23) | `features/cart,checkout`, `domain::orders` | AD-4, AD-9, AD-11 |
| Orders and tracking (FR-24–FR-28) | `domain::delivery`, `core/delivery`, `features/order` | AD-8 |
| Language and currency (FR-29–FR-31) | ARB files, `core/currency`, `domain::currency` | AD-4, AD-10 |
| Profile, addresses, wishlist (FR-32–FR-35) | `store::users/addresses/wishlist`, `integrations::geocoding` | AD-2, AD-16 |
| Push (FR-36–FR-39) | `store::devices`, jobs `push_stage`, `integrations::fcm` | AD-7 |
| Offline, errors, empty states, layout (FR-40–FR-45) | `core/store`, `core/errors`, `core/ui/adaptive` | AD-11, AD-12 |
| Tips (FR-46–FR-51) | `features/tip`, listener in `main.dart`; no backend | AD-11; FR-51 (no API dependency, lint test) |
| Integrity and rate limits (FR-54–FR-56) | `api` layers, Cloudflare rule | AD-13, AD-14 |
| Seed CLI and admin commands (FR-17.AC-5/8, FR-57–FR-61) | `crates/seed` (`seed`, `verify`, `reviews`, `flags`) | AD-2, AD-15, AD-16 |
| Kill switches (NFR-S6) | `flags`, `GET /config` | AD-15 |
| External-system rules S-1..S-5, S-8 | `integrations::http::OutboundClient`, `system_blocks`, `system_holds`, `system_throttle_events`, `core/integrations` + `IntegrationGate` | AD-15, AD-16, AD-19, AD-21 |
| Infrastructure and operations (FR-65–FR-67) | `terraform/`, `ansible/`, `.github/workflows/` | AD-17 |
| Public privacy, account-deletion and support pages (FR-10.AC-6, FR-17.AC-10, NFR-P2, NFR-P3, NFR-P5) | `web/` (static HTML, no scripts or external resources); hosting in story 12-2 | AD-17 |

## Deferred

- **Exact crate and package versions:** bound by the scaffold story with a web check (no web access in this run).
- **Facebook data deletion:** an instructions URL (FR-10.AC-6 default, OQ-4). A callback endpoint waits for Meta to require one.
- **Single-use App Check tokens for writes; DPoP:** v2 (NFR-S5 accepted risk).
- **Server-side cart sync, live exchange rates, road routes:** out of scope. The seams are AD-4 (rate source behind `domain::currency`) and AD-8 (`position_at`).
- **Multi-replica concerns** (shared rate-limit store, leader election): `SKIP LOCKED` already keeps jobs safe. Per-user limits become per-replica approximations until a shared store is needed.
- **Secret rotation automation:** manual Ansible runs on a quarterly owner calendar. Automation can wait until there is more than one operator.
- **Deleted users in backups:** restoring a backup up to 30 days old would bring back deleted accounts. The restore runbook and privacy-policy wording are an open question for Veronel (Security & Compliance) and the owner. Options: keep marker hashes for the backup retention period (this conflicts with the FR-10.AC-9 expiry), or record deletions in a restore-replay list.
- **Source-register rows:** the register has no rows yet, so every `System` variant is refused until the owner approves its row (AD-16). Veronel (Security & Compliance) drafts the `Proposed` rows from the AD-16 variant list. Approval is the owner's alone.
- **Exact rate-limit numbers** beyond the AD-14 defaults are tuned after the FR-56.AC-2 load test.
- **Visual design tokens:** owned by `DESIGN.md`. The architecture only requires that they come in through one theme in `core/ui`.
