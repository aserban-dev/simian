---
title: 'Cache-then-network repositories with TTL, pull to refresh and offline banner'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '6b24291bdb5bd8dcfebbf786b53d4697a28e191d'
review_loop_iteration: 0
followup_review_recommended: true
context: ['{project-root}/mobile/CLAUDE.md', '{project-root}/_bmad-output/implementation-artifacts/epic-3-context.md']
warnings: ['oversized']
deferred:
  - summary: >-
      Product-page caching (ProductPage encode/decode, offline listing from cache) has no widget test.
    evidence: |-
      Only categories:<lang> entries are seeded in offline_cache_test.dart; a broken ProductPage decode would be treated as a miss and pass every online test.
    location: >-
      mobile/lib/features/catalogue/data/catalogue_repository.dart:47
    severity: medium
  - summary: >-
      The offline banner is tested only in the Material NavigationBar layout, not the NavigationRail (>= 840 dp) or Cupertino (iOS) branches.
    evidence: |-
      connectivity_test.dart and offline_cache_test.dart pump at 400x800 with no platform variant.
    location: >-
      mobile/lib/core/ui/adaptive/adaptive_shell.dart
    severity: low
  - summary: >-
      cache_entries is never evicted; stale cursor pages accumulate.
    evidence: |-
      Each products:<cat>:<lang>:<cursor> key is upserted and never deleted.
    location: >-
      mobile/lib/core/store/cache_then_network.dart
    severity: low
  - summary: >-
      The listing pull-to-refresh widget test does not change the response, so it cannot show the refreshed page replaced the old one; no widget test of a failed listing refresh.
    evidence: |-
      offline_cache_test.dart listing refresh test only asserts a cursor-less /products request and that Product p1 is visible.
    location: >-
      mobile/test/features/catalogue/offline_cache_test.dart
    severity: low
  - summary: >-
      The offline probe keeps firing every 15 s while the app is backgrounded.
    evidence: |-
      ConnectivityNotifier's Timer.periodic has no lifecycle pause.
    location: >-
      mobile/lib/core/connectivity/connectivity.dart
    severity: low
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

### 2026-12-06 — Review pass
- verdicts: 34 findings — high 1, medium 7, low 15, false 6, maybe-false 5
- findings:
  - `[medium]` `[patch]` Blind: listing refresh `.last` returns the cached page when the forced fetch fails, dropping pages 2+ — `cacheThenNetwork` now rethrows a failed fetch when `force` is set (after emitting the cache), so `refresh()` catches and keeps the listing; helper test added.
  - `[medium]` `[patch]` Blind: `_subs` list misaligned with `_pages` after `refresh()` — `_subs` is now a map keyed by page index.
  - `[low]` `[patch]` Blind: failed cache write hides a fetched value — `store.put` errors are caught; the value is still yielded.
  - `[low]` `[patch]` Blind: future-dated entry stays fresh — a negative age counts as expired; test added.
  - `[false]` `[reject]` Blind: 502/503 counted online — the intent says any HTTP response means online.
  - `[low]` `[patch]` Blind: probes can overlap — an in-flight guard skips a tick while a probe runs.
  - `[low]` `[reject]` Blind: no auto-reload on reconnect — not in the intent; Retry is shown; fix adds new listeners.
  - `[low]` `[defer]` Blind: `cache_entries` grows without eviction — deferred.
  - `[medium]` `[patch]` Blind: v1 → v2 migration untested — test `AC-1 a v1 store upgrades to v2 with cache_entries and keeps its rows` added.
  - `[low]` `[patch]` Blind: banner not announced to screen readers — strip wrapped in `Semantics(liveRegion: true)`.
  - `[low]` `[reject]` Blind: connectivity/simian_client import each other — legal in Dart, no named breakage; restructuring is more than a direct fix.
  - `[low]` `[defer]` Blind: listing refresh widget test does not check the result — deferred.
  - `[medium]` `[patch]` Edge: listing refresh offline cuts listing to the cached first page — same root cause and fix as the first Blind row.
  - `[low]` `[reject]` Edge: `loadMore` Future may never complete when its subscription is cancelled — no caller awaits it in a way that hangs (scroll trigger ignores it); fix needs per-index completers.
  - `[high]` `[patch]` Edge: `OfflineBanner` returns `child` online and `Column>Expanded>child` offline, so going offline rebuilds the shell and loses tab/navigator state — always builds the same Column; only the strip and the top-padding removal are conditional.
  - `[low]` `[patch]` Edge: failed `store.put` loses fetched value — same as Blind row.
  - `[low]` `[patch]` Edge: negative age counts as fresh — same as Blind row.
  - `[low]` `[patch]` Edge: overlapping probes — same as Blind row.
  - `[low]` `[defer]` Edge: probe fires while backgrounded — deferred.
  - `[maybe-false]` `[reject]` Edge: interceptor holds a disposed notifier if `connectivityProvider` rebuilds — the interval provider is a constant in production; would need a rebuild path to settle; only low if true.
  - `[maybe-false]` `[reject]` Edge: a request started before a successful probe can flip back to offline — would need timing evidence; transient, low if true.
  - `[low]` `[defer]` Edge: unbounded cursor-page cache — same as Blind eviction row.
  - `[medium]` `[patch]` Gap: v1 → v2 upgrade untested — same as Blind migration row.
  - `[medium]` `[defer]` Gap: product-page caching untested at widget level — deferred (budget; repository path shares the tested helper).
  - `[low]` `[defer]` Gap: banner in rail and Cupertino layouts untested — deferred.
  - `[maybe-false]` `[reject]` Gap other: stale notifier in interceptor — same as Edge row.
  - `[false]` `[reject]` Intent a: no banner while browsing a fresh cache with no signal — the Approach defines status from request outcomes (Design Notes); not a defect against the intent.
  - `[medium]` `[patch]` Intent b: failed listing refresh with a cache drops pages; domain test used `Stream.error` — fixed via forced-fetch rethrow, so the real helper now produces what the domain test fakes.
  - `[false]` `[reject]` Intent c: HTTP-error refresh not explained — the intent ties the banner to transport failure; data is kept.
  - `[maybe-false]` `[reject]` Intent d: cold-cache listing offline copy untested — `LoadErrorView` is shared and its offline copy is tested on Home; low if true.
  - `[false]` `[reject]` Intent e: widget level asserts only final state — the helper test asserts both emissions in order; matrix row covered.
  - `[false]` `[reject]` Intent f: refresh only forces page 1 — R4b is a defensible reading; later pages follow the TTL.
  - `[false]` `[reject]` Intent g: test AC ids differ from FR ids in comments — tests use the story ACs as T-1 requires.
  - `[maybe-false]` `[reject]` Intent h: `isTransportFailure` cases `badCertificate`/`transformTimeout` untested — the mapping is a plain switch; low if wrong.

## Auto Run Result

Status: done

**Summary:** Catalogue categories and product pages are read through a `catalogue`-scope Drift cache (`cache_entries`, schema v2) with a 24 h TTL and an injected clock. A Dio interceptor and a `/healthz` probe drive an offline banner on every tab and the "needs a connection" error copy. Home and listings have pull to refresh. Round 2 recovered round 1's work, which had timed out, and applied the review patches.

**Files changed:**
- `mobile/lib/core/store/app_database.dart` (+ `.g.dart`): `CacheEntries` table, v2 migration, `catalogue` scope.
- `mobile/lib/core/store/cache_then_network.dart`: `CacheStore`, `clockProvider`, `cacheThenNetwork` helper.
- `mobile/lib/core/connectivity/connectivity.dart`, `offline_banner.dart`: status notifier, interceptor, probe, banner.
- `mobile/lib/core/api/simian_client.dart`: installs the interceptor.
- `mobile/lib/features/catalogue/data/catalogue_repository.dart`, `domain/listing_controller.dart`, `ui/home_screen.dart`, `ui/listing_screen.dart`: cached streams, refresh.
- `mobile/lib/core/ui/adaptive/adaptive_shell.dart`, `core/ui/load_error_view.dart`, `core/l10n/*`: banner placement, offline copy (en and es).
- Tests: `test/core/store/cache_then_network_test.dart`, `test/core/connectivity/connectivity_test.dart`, `test/features/catalogue/offline_cache_test.dart`, `test/features/browse_fakes.dart`, `test/features/catalogue/domain_test.dart`.

**Review:** 8 patched entries (high 1, medium 3, low 4), 5 deferred (see the `deferred` frontmatter), and the rest rejected with the reasons in the triage log.

**Follow-up review recommended:** yes. One high was patched: the `OfflineBanner` tree change. It has no widget test proving that tab and navigator state survive going offline and coming back.

**Verification:** from `mobile/`, `flutter analyze` reports no issues and `flutter test` passes 183 tests. `dart format --set-exit-if-changed lib test` is clean. `dart format .` also reformats 20 files in the generated `packages/simian_api/`; that was already true before this story, and those files were left unchanged because they are generated (C-M3).

**Residual risks:** NFR-PF2 (≤ 2 s on the reference device) is not measured on a device. Product-page cache decode is covered only indirectly.
