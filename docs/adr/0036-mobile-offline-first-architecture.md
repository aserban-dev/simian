# 0036. Build the app feature-first with Riverpod, go_router and one Drift database with catalogue and user scopes

- **Status:** Accepted
- **Date:** 2026-12-05
- **Deciders:** Loredan (Architect)
- **Stage / story:** stage 4
- **Rules touched:** C-M1..C-M5, FR-9, FR-19, FR-20, FR-38, FR-40, FR-41, FR-45, FR-50, NFR-A*, NFR-L1

## Context

The app is offline-first (FR-40, FR-41). It clears user data but keeps the catalogue on sign-out (FR-9). It must start the purchase listener before any screen (FR-50), route notification taps from any state (FR-38) and render platform-native conventions (EXPERIENCE.md Foundation). Spine AD-11.

## Options considered

| Option | Pros | Cons |
|---|---|---|
| A. Riverpod + go_router + Drift (SQLite), feature-first folders | Typed, testable state; declarative deep links; relational cache with migrations | Code generation (build_runner) |
| B. Bloc + Navigator 2.0 by hand + Hive | Popular | Hive is a key-value store with no typed migrations; more routing boilerplate |

## Decision

Option A. There is one Drift database with a `catalogue` scope (TTL 24 h, survives sign-out) and a `user` scope (cart, orders, addresses, wishlist, profile), which only `UserSession` wipes: on sign-out (after a best-effort push-token unregistration), after account deletion, and on a 401 `unauthenticated` that persists after one forced ID-token refresh. A 401 `integrity_required` only refreshes the App Check token and retries once. `core/push` alone handles notification taps and routes them through `go_router`. Repositories emit cached data, then fetch and upsert. Online-only actions (checkout, tip, review submit, address save) are never queued. `main()` initialises Firebase and the `in_app_purchase` listener before `runApp`. All routes and deep links are defined in one `go_router` table. Platform-adaptive widgets live in `core/ui/adaptive`. All strings are in ARB files (en, es). Images use `cached_network_image`.

## Consequences

- Hidden reviewers (FR-17.AC-9) and device language and currency are kept in the `catalogue` scope, since they are device-level.
- The tip feature has no dependency on the API client (lint test, FR-51).

## Compliance

User data on the device is wiped on sign-out and deletion (NFR-P5). No tip history is kept (FR-51.AC-2).
