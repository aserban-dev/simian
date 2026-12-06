---
title: 'Cache-then-network repositories with TTL, pull to refresh and offline banner'
type: 'feature'
created: '2026-12-06'
status: 'in-review'
baseline_revision: '6b24291bdb5bd8dcfebbf786b53d4697a28e191d'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/mobile/CLAUDE.md', '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md']
warnings: ['oversized']
deferred: []
---

<intent-contract>

## Intent

**Problem:** Catalogue screens (Home categories, listings) read only from the network, so with no signal a guest sees errors instead of what they already browsed, and nothing tells them they are offline (FR-40, FR-41).

**Approach:** Add a `catalogue`-scope Drift cache table and a generic cache-then-network helper in `core/store` (emit cache, fetch when missing/expired/forced, upsert, emit fresh; 24 h TTL with an injected clock). Make `CatalogueRepository` cache categories and product pages through it. Add `core/connectivity`: a status notifier fed by a Dio interceptor (transport failure → offline, any HTTP response → online) with a periodic `/healthz` probe while offline, a persistent offline banner in the shell, and offline-aware "needs a connection" copy in `LoadErrorView`. Add pull to refresh on Home and listings.

## Boundaries & Constraints

**Always:** Only repositories/`core/store` write Drift (C-M2); new table is in `AppDatabase.tableScopes` as `catalogue`; all copy in en+es ARB (C-M4); clock and probe interval injected, no wall-clock in tests (T-5); tests named with AC ids (T-1); no network in tests (T-3).

**Never:** No new pub dependency (no `connectivity_plus`); no caching of product detail (outside touches); no queuing of writes; no change to the generated client or contract; no error-mapper work (story 3-7).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Warm fresh cache | entry < 24 h | emits cached value; no request | none |
| Expired cache, online | entry ≥ 24 h | emits cached, then fetched value; row upserted | none |
| Expired cache, offline | entry ≥ 24 h, fetch fails | emits cached value only | fetch error swallowed |
| Cold cache, offline | no entry, fetch fails | stream errors | screen shows LoadErrorView (offline copy) |
| Forced refresh | pull to refresh | fetch even if fresh; upsert; UI updates | failure keeps old data, banner explains |
| Connectivity | transport error → response | banner shown → hidden | probe every interval while offline |

</intent-contract>

## Code Map

- `mobile/lib/core/store/app_database.dart` -- add `CacheEntries(key PK, body JSON text, fetchedAt ms)`; schemaVersion 2 + `onUpgrade` createTable; scope `catalogue`.
- `mobile/lib/core/store/cache_then_network.dart` (new) -- `CacheStore` (read/put), `clockProvider`, `cacheTtl = 24h`, `cacheThenNetwork<T>()` stream.
- `mobile/lib/core/connectivity/connectivity.dart` (new) -- `NetworkStatus`, `ConnectivityNotifier`, `ConnectivityInterceptor`, `isTransportFailure`, `connectivityProvider`, `connectivityProbeIntervalProvider`.
- `mobile/lib/core/connectivity/offline_banner.dart` (new) -- slim non-dismissible strip, palette `offlineBanner`, cloud-off icon, l10n `offlineBanner`.
- `mobile/lib/core/api/simian_client.dart:27` -- `defaultApiProvider` installs `ConnectivityInterceptor` once on the dio (tests override `dioProvider`, so not there).
- `mobile/lib/features/catalogue/data/catalogue_repository.dart` -- `categories()` → `Stream`, `productPage()` → `Stream`, `refreshCategories()`; JSON via `standardSerializers` from `simian_api`.
- `mobile/lib/features/catalogue/domain/listing_controller.dart` -- consume page streams (later emission replaces that page, drops later pages), `refresh()`.
- `mobile/lib/features/catalogue/ui/home_screen.dart`, `listing_screen.dart` -- `RefreshIndicator`.
- `mobile/lib/core/ui/adaptive/adaptive_shell.dart` -- `OfflineBanner` above the shell body.
- `mobile/lib/core/ui/load_error_view.dart` -- offline copy `offlineNeedsConnection` when status offline.
- `mobile/lib/core/l10n/app_{en,es}.arb` + regenerated `app_localizations*.dart`.
- `mobile/test/features/browse_fakes.dart` -- add in-memory `AppDatabase` override and fixed clock.

## Tasks & Acceptance

**Execution:**
- `core/store` -- table, migration, helper -- AC-1, AC-2.
- `core/connectivity` -- notifier, interceptor, probe, banner -- AC-3.
- `features/catalogue/data` + domain + ui -- cached streams, pull to refresh -- AC-1, AC-2.
- tests: `test/core/store/cache_then_network_test.dart`, `test/core/connectivity/connectivity_test.dart`, `test/features/catalogue/offline_cache_test.dart`.

**Acceptance Criteria:**
- AC-1: Given a cached categories entry, when Home opens with an API that never answers, then the categories show at once; given an expired entry and a working API, the fresh value replaces the cached one and the row is upserted.
- AC-2: Given an entry older than 24 h and an API that fails with a transport error, then the cached data still shows; given a fresh entry, pull to refresh issues a request and shows the new data.
- AC-3: Given a transport failure, then the offline banner shows on every tab; when a later request (or probe) gets a response, the banner disappears; when a no-cache load fails offline, the error view says it needs a connection.
- AC-4: Given a warm cache and an API that never answers, when the app cold-starts, then Home is interactive (category tiles tappable) without waiting for the network.

## Design Notes

- Fresh entries (< 24 h) are not refetched; that is what the TTL is for. Expired or missing entries fetch in the background.
- Banner state is inferred from request outcomes, not from OS signals, so it reflects actual backend reachability and needs no new plugin.

## Verification

**Commands:**
- `cd mobile && dart format --set-exit-if-changed . && flutter analyze && flutter test` -- expected: all pass.

**Manual checks (if no CLI):**
- NFR-PF2 (≤ 2 s on the reference device) needs a device measurement; the widget test proves Home renders from cache without the network.

## Spec Change Log

## Review Triage Log
