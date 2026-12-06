# mobile

The Flutter app (iOS and Android). Flutter is pinned in `.fvmrc` (3.35.7); packages are pinned by `pubspec.lock`. Run every command from `mobile/`.

## Commands

- Get packages: `flutter pub get`
- Format check: `dart format --output=none --set-exit-if-changed lib test` (C-M1). Do not format `.`: that would rewrite the generated `packages/simian_api/` (C-M3).
- Analyze: `flutter analyze` (expected: no issues; `analysis_options.yaml` excludes `packages/simian_api/**`)
- Test: `flutter test` (in-memory Drift, fake Dio adapter and fake image cache manager, no network, T-3)
- Regenerate code after changing Drift tables: `dart run build_runner build --delete-conflicting-outputs`
- Regenerate localisations after changing ARB files: `flutter gen-l10n`
- Regenerate integration approvals after `docs/source-register.md` or `contract/client-integrations.yaml` changes: `dart run tool/gen_approvals.dart` (`--check` exits 1 when `lib/core/integrations/approvals.g.dart` is stale; CI job `mobile` runs it)
- Build Android: `flutter build apk --debug --flavor dev --dart-define-from-file=config/dev.json`
- Build iOS: `flutter build ios --debug --no-codesign --flavor dev --dart-define-from-file=config/dev.json`
- Run: `flutter run --flavor dev --dart-define-from-file=config/dev.json`

Replace `dev` with `staging` or `prod`. The flavor and the config file must name the same environment; the app fails at startup otherwise.

## Known pitfalls

- Always pass `--flavor`. The base iOS `Debug`/`Release`/`Profile` configurations and the `Runner` scheme are unflavored and use the prod bundle id; a build without a flavor has an empty display name and fails at startup.
- Release builds of every flavor still use the debug signing config, and only the debug and profile Android manifests declare `INTERNET`, so an Android release build cannot reach the API or the CDN although the Shop tab now loads data (story 1-6). Both are deferred to a release story.
- `cached_network_image` (story 1-6) adds native plugins that have not yet been through a Gradle or CocoaPods build.
- Only the `dev` flavor has been built on each platform; `staging` and `prod` builds are not yet verified.
- CI job `mobile` (story 12-3) runs `flutter analyze` and `flutter test`; the orchestrator's `tests` gate does not yet. Run them yourself before you push.
- The Android adaptive and notification icon XML (story 13-1) has not been through a Gradle or Flutter build yet. `ic_stat_simian` is not yet referenced by `AndroidManifest.xml`; the push-notification story must add the FCM `default_notification_icon` meta-data. The adaptive icon has no monochrome (themed) layer.
- Master–detail (story 3-8): Back leaves the listing instead of clearing the selected product, and the selection is not reset when the locale changes. The home category grid still uses a max-extent grid with a fixed aspect ratio, and the loading and error states of home and subcategories have no `SafeArea`. The layout has not been run on a device or simulator.
- Home, subcategories and product detail still show a spinner while loading, not skeletons (story 3-7); a later story converts them. No screen uses `EmptyState` yet: the screens that own the seven empty states wire it in.
- The offline probe (story 3-6) keeps running every 15 s while the app is in the background; it has no lifecycle pause yet.
- On a UTC host, the `formatDeliveryWindow` tests cannot detect a missing `toLocal()`. After changing time-zone code, also run them with a non-UTC zone, for example `TZ=America/Los_Angeles flutter test test/core/delivery`. Tests that format dates must first call `initializeDateFormatting()` (from `package:intl/date_symbol_data_local.dart`).

## Flavors and config (AD-1)

- Flavors `dev`, `staging`, `prod`: Android product flavors (dimension `env`) in `android/app/build.gradle.kts`; iOS schemes of the same names with configurations `{Debug,Release,Profile}-<env>` and `ios/Flutter/<Config>-<env>.xcconfig`. Each flavor has its own bundle id and app name.
- Environment values live only in `config/<env>.json` (`SIMIAN_ENV`, `SIMIAN_API_BASE_URL`, `SIMIAN_CDN_BASE_URL`) and are read by `lib/core/config/app_config.dart`. Never put a config value or a secret in `lib/` (C-4); a test fails if one appears.
- Adding a config key: add it to all three files and to `AppConfig`; the config test checks the key sets match.

## Layout rules

- `lib/main.dart` bootstraps (config, `ProviderScope`); `lib/app.dart` is the `MaterialApp.router`.
- `lib/core/`: `api` (see below), `config`, `connectivity` (see below), `delivery` (see below), `errors` (`AppErrorCode` and the mapper, AD-12; see below), `l10n` (ARB files and generated `AppLocalizations`), `router` (`go_router`, four-tab `StatefulShellRoute`), `store` (Drift), `ui/adaptive` (platform widgets, breakpoints and the shell; see below).
- `lib/core/ui/theme/`: the one theme (story 1.7). `SimianPalette` (a `ThemeExtension`, light and dark) holds the DESIGN.md colour tokens by name; `simian_tokens.dart` holds spacing, radii and shadows; `SimianTheme.light()/dark()` builds `ThemeData` (`ThemeMode.system`, no in-app switch). Change a token in DESIGN.md (`_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/`) and here together: a test compares them. Every text/background pair is in `SimianPalette.textPairs`, and a test requires WCAG 2.x contrast of at least 4.5:1 in both themes. Text roles set only family and weight (display/title Fredoka, body/label/meta Nunito, `textTheme.price` Nunito 800 tabular); never hard-code a font size. Read colours with `context.palette`.
- Fonts are bundled from `assets/fonts/<family>/` (static instances; `OFL.txt` and `SOURCE.md` with origin and sha256 beside them), never fetched at runtime (no `google_fonts`). A new TTF must be declared in `pubspec.yaml` and listed in its `SOURCE.md`; a test checks both.
- `assets/brand/`: `peek.svg` source artwork and `README.md` (OD-1: Peek). `lib/core/ui/brand/simian_logo.dart` draws it with a `CustomPainter` and a localised label.
- Launcher icons (story 13-1): the iOS `AppIcon.appiconset` PNGs and the Android `mipmap-*/ic_launcher.png` are generated by `python3 store/assets/generate.py` (from the repo root) from `store/assets/src/icon.svg`; never edit them by hand. The adaptive icon (`mipmap-anydpi-v26/ic_launcher.xml`, `drawable/ic_launcher_foreground.xml`, `values/ic_launcher_background.xml`) and the notification icon `drawable/ic_stat_simian.xml` are hand-written vector drawables; change them together with `peek.svg`. See `store/README.md`.
- `lib/core/ui/adaptive/`: `usesCupertino(context)` (iOS and macOS from `Theme.of(context).platform`), `AdaptiveSwitch`, `AdaptiveProgressIndicator`; the shell's bottom bar is a `CupertinoTabBar` on iOS and a `NavigationBar` elsewhere. Use these instead of picking a platform widget in a feature.
- `lib/core/ui/adaptive/breakpoints.dart` (story 3-8, FR-45) is the only source of breakpoints; never hard-code a width in a feature.
  - Width classes (`WindowSize`, `windowSizeFor`/`windowSizeOf`): compact < 600, medium 600–839, expanded ≥ 840 dp. `isPhone(size)` is true when the shortest side is < 600 dp, in any orientation; a phone always keeps the phone layout (bottom bar, no master–detail).
  - `gridColumnsFor(size, textScale:)`: phone 2 (3 in landscape), tablet 4 at medium and 5 at expanded width; at text scale ≥ 2 the count halves (minimum 1). `screenMarginFor`: 16 compact, 24 otherwise; `gridGutter` 12.
  - `usesMasterDetail(size)`: tablets at expanded width, or at medium width in landscape.
  - `AdaptiveShell` shows the `NavigationRail` only on a tablet at expanded width, inside a `SafeArea` and scrollable at large text; otherwise the bottom bar.
  - Screen bodies sit in `SafeArea(top: false)` with the breakpoint margin, so landscape notch and system-bar insets never cover content.
- `lib/core/delivery/` (story 6-1, AD-8, ADR 0033): pure Dart functions with no clock, UI, network or storage.
  - `stageAt(DeliveryTimestamps, now)` returns a `DeliveryStage`. A boundary instant belongs to the later stage.
  - `positionAt(origin, destination, shippedAt, deliveredAt, now)` returns a `GeoPoint` on a straight line, using `elapsedFraction` clamped to [0, 1].
  - `formatDeliveryWindow(outForDeliveryAt, deliveredAt, locale)` formats in the device time zone (`toLocal()`), for example `Tue 8 – Wed 9 Dec`.
  - Always pass `now` in; never call `DateTime.now()` here (T-5). Invalid or out-of-order timestamps throw `ArgumentError` and are never coerced (C-7). Stage labels and copy belong to the feature UI (story 6-2), not here.
- `lib/core/api/` (story 1-6): `apiBaseUrlProvider`; `simian_client.dart` with `dioProvider` (the one `Dio`; tests override it with a fake adapter), `defaultApiProvider` (the generated `DefaultApi`), `apiLangFor(locale)` (`en`/`es`, else `en`), `cdnUrlProvider` and `cdnImageUrl(base, path)` (`SIMIAN_CDN_BASE_URL` + path), `imageCacheManagerProvider` (disk cache; tests override it) and `CdnImageView`. Show every CDN image through `CdnImageView`: it picks `thumbnail_path` (lists) or `detail_path` (carousel), shows a placeholder and a fallback icon, and uses `alt_text` as its semantic label.
- `lib/core/store/cache_then_network.dart` (story 3-6, AD-11): `CacheStore` (read and upsert rows of the `catalogue`-scope `cache_entries` table: key, JSON body, `fetchedAt`), `clockProvider`, `cacheTtl` (24 h) and `cacheThenNetwork<T>()`.
  - The stream emits the cached value, then fetches when the entry is missing, expired (age ≥ TTL, or negative) or `force` is set, upserts it and emits the fresh value.
  - A failed fetch after a cached emission is swallowed, unless `force` is set: then it is rethrown so pull to refresh can keep the old data. With no cache the stream errors. A failed cache write still yields the fetched value.
  - Cache catalogue reads through it; never write Drift outside `core/store` or a repository (C-M2). Product detail is not cached, and `cache_entries` is never evicted yet.
- `lib/core/integrations/` (story 2-6, AD-21, NFR-S6, NFR-P6): the only place that decides whether a provider SDK may start.
  - `approvals.g.dart` is generated by `tool/gen_approvals.dart` (sorted, deterministic): `approvedRows` (register rows whose Status is `Approved`/`Approved <date>`, read like the API's `approved_systems`), `adapterRows` and `keyAdapters` (from the contract). A test fails when it is stale.
  - `IntegrationGate(switches)`: `keyOn(key)` = every row of every adapter of the key approved and the switch true; `enabled(Adapter)` = every row of the adapter approved and some key listing it `keyOn` (so `firebaseCore` is on when any Firebase feature is). Approval comes first; a missing key, adapter or switch is off. `integrationGateProvider` reads `clientSwitchesProvider`, else the flavor defaults. Start an SDK only when `enabled` is true; never add a provider SDK without its `Approved` register rows.
  - `core/config/client_config_repository.dart`: `ClientConfigRepository.switches()` caches `GET /config` as a flattened `{dotted.key: bool}` JSON map under key `config` (5 min TTL, `cacheThenNetwork`); with no cache and a failed fetch it emits `flavorDefaults(env)` (`core/config/flavor_defaults.dart`: all off except `reviews.write_enabled`, every flavor).
  - Native auto-start is off: the main `AndroidManifest.xml` removes `FirebaseInitProvider` (`tools:node="remove"`) and sets the FCM and Facebook auto-init/log/advertiser-id meta-data to `false`; `ios/Runner/Info.plist` (the only Runner plist) sets the same `Firebase*`/`Facebook*` keys to `false`. `test/core/integrations/manifest_test.dart` checks every source set. A plugin story must keep these when it adds its SDK.
- `lib/core/connectivity/` (story 3-6, FR-41): status comes from request outcomes, not OS signals (no `connectivity_plus`).
  - `ConnectivityInterceptor` (installed on the shared `Dio` by `defaultApiProvider`) sets `connectivityProvider` offline on a transport failure (`isTransportFailure`) and online on any HTTP response, including 5xx.
  - While offline, `ConnectivityNotifier` probes `GET /healthz` every `connectivityProbeIntervalProvider` (15 s), skipping a tick while a probe runs.
  - `OfflineBanner` (in `AdaptiveShell`, every tab) is a non-dismissible live-region strip. It always builds the same `Column` so going offline keeps tab and navigator state; keep it that way. Load errors use `ErrorPanel` (`core/ui/states`, story 3-7), which maps the exception itself: a connection error shows the offline copy, a timeout the unreachable copy. `isTransportFailure` lives in `core/errors` and is re-exported here.
- `lib/core/errors/error_mapper.dart` (story 3-7, AD-12, FR-42) is the only place that maps errors; a screen never maps one itself.
  - `appErrorCodeOf(error, deviceOnline:)` turns a thrown error (the problem+json `code` of a Dio response, or a transport failure) into an `AppErrorCode`; an unknown code maps to the generic retry message, and a 5xx without a known code to the backend message. `errorMessage(l10n, code)` is an exhaustive switch over one `error*` ARB key per code; `retryLikelyHelps(code)` is false for `notFound`, `validationFailed`, `geocodeNoMatch`, `unauthenticated` and `integrityRequired`.
  - Never show raw server text, a status code or a stack trace. A new `AppErrorCode` needs its `error*` key in `app_en.arb` and `app_es.arb`.
- `lib/core/ui/states/` (story 3-7, FR-42, FR-43, UX-DR14): use these for every load error, empty state and skeleton.
  - `ErrorPanel(error:, onRetry:, deviceOnline:)`: inline (never a dialog), live-region panel with an icon, the mapped message, Retry, and "Go to Home" when `!retryLikelyHelps` and a `GoRouter` is in scope. It replaced `LoadErrorView` and the `loadErrorMessage` string.
  - `EmptyState(kind:, onAction:)`: the seven `EmptyStateKind`s, each with a `Mascot` pose, one `titleLarge` line and one `FilledButton`; mascot and message form one semantics group.
  - `Mascot`/`MascotPainter`: a `CustomPainter` (no SVG package) that draws the shapes of `assets/mascot/*.svg` (`basket`, `parcel`, `binoculars`, `map-pin`; see `assets/mascot/README.md`). Change an SVG and its painter together. Size is `min(160, 160 / textScale)`, never under 96.
  - `SkeletonBlock(height:, width:, radius:)`: a `surfaceSunken` box with a shimmer that is static when `MediaQuery.disableAnimationsOf` is true (read once in `didChangeDependencies`); excluded from semantics; a null width fills the parent. `ProductCardSkeleton` uses it.
- Features go in `lib/features/<feature>/{data,domain,ui}`; a feature never imports another feature's `data` or `ui`.
  - `catalogue` (story 1-6, cached in story 3-6): `CatalogueRepository` (`categories()` and `productPage()` return cache-then-network `Stream`s, keys `categories:<lang>` and `products:<cat>:<lang>:<cursor>`, JSON through `standardSerializers`; `refreshCategories()` forces a fetch); Home and listings have pull to refresh (`ListingController.refresh()` forces page 1 and keeps the listing if it fails; a later emission of a page replaces it and drops the pages after it); `domain/money.dart` (`formatEurMinor`: money stays `int` minor units until display, `€19.99` in `en`, `19,99 €` in `es`) and `domain/listing_controller.dart` (keyset cursor paging, duplicate ids dropped, `loadMore()` is a no-op while loading or done); `ui/` home grid, subcategory list, infinite listing with skeletons and an end marker, `ProductCard` (one Semantics node; `selected` draws a thicker outline and sets `Semantics(selected: true)`) and price/rating widgets (`null` rating shows "No ratings yet").
  - The listing (story 3-8) lays cards out in content-sized rows (`SliverList` of `Row`s with `gridColumnsFor` columns), so heights follow the text and 200% text never clips; do not go back to a fixed-aspect grid. When `usesMasterDetail` holds it shows the listing (40%) beside a detail pane (60%): a tap selects the product in the listing state and replaces the pane, with no navigation, and the pane shows the `selectProductHint` placeholder until then. Otherwise a tap pushes `/shop/product/:id`.
  - `ListingScreen` takes a `detailBuilder`; `app_router.dart` passes `ProductDetailView`, so `catalogue` never imports `product/ui`. The router is the only place that joins features.
  - `product` (story 1-6): `ProductRepository`, `ProductDetailView` (embeddable, no `Scaffold` or app bar; story 3-8) and `ProductDetailScreen` (the routed page around it), with a `PageView` carousel labelled "n of m". It imports only `catalogue/domain`, so its price and rating widgets duplicate the catalogue's.
- Shop routes: `/shop` (home grid), `/shop/category/:id`, `/shop/listing/:id`, `/shop/product/:id`. Browsing needs no sign-in.
- State is Riverpod; navigation is `go_router` only.
- Only `lib/core/store` defines Drift tables. Each table belongs to the `catalogue` or `user` scope in `AppDatabase.tableScopes`; `clearScope(StoreScope.user)` leaves the catalogue intact.
- `AppDatabase.schemaVersion` is 2 (story 3-6 added `cache_entries`). A new table bumps it, adds an `onUpgrade` step, regenerates `app_database.g.dart` and adds an upgrade test from the previous version, as `test/core/store/cache_then_network_test.dart` does for v1 → v2.
- Tests never use the wall clock or a real timer interval (T-5): override `clockProvider` and `connectivityProbeIntervalProvider`, and use the in-memory `AppDatabase` and fixed clock from `test/features/browse_fakes.dart`.
- Every user-facing string comes from `AppLocalizations` (`app_en.arb` is the template, `app_es.arb` Spanish, English fallback). A test fails on a string literal passed to `Text` or a user-facing named parameter.
- Generated files (`*.g.dart`, `lib/core/l10n/app_localizations*.dart`) are committed and never edited by hand.

## Generated API client (`packages/simian_api/`, story 1-3, C-M3, ADR 0029)

- A Dart package generated from `backend/openapi/simian.yaml` by `openapi-generator-cli` 7.17.0 (`dart-dio`, `built_value`, `enumUnknownDefaultCase=true`). Never edit `lib/`, `doc/`, `README.md`, `pubspec.yaml` or `analysis_options.yaml` by hand.
- Regenerate after any contract change: `./tool/generate.sh` (from `mobile/packages/simian_api/`). It needs `java`, `curl`, `shasum` and `dart`, downloads the checksum-verified jar from Maven Central into the ignored `tool/.cache/` on first use, deletes `lib/` and `doc/`, generates and runs `build_runner`. Then `git status --porcelain .` must be empty for an unchanged contract (AC-3).
- `.openapi-generator-ignore` keeps `tool/` and the hand-written tests (`test/contract_round_trip_test.dart`, `test/contract_generation_test.dart`, `test/config_contract_test.dart`, `test/contract_identity_test.dart`, `test/contract_devices_test.dart`) from being overwritten. A new hand-written test file must be added there, or `generate.sh` deletes it.
- Test: `dart test` (from `mobile/packages/simian_api/`). It covers nullable and enum round-trips and maps an unknown `ProblemCode` to the unknown-default case instead of throwing (AD-12). `config_contract_test.dart` (story 2-1) checks that a `ClientConfig` decodes and re-encodes to exactly the AD-15 client keys plus the four `ratelimit.*` keys, that a missing key throws `DeserializationError`, and that `DefaultApi.getConfig` exists. `contract_identity_test.dart` (story 4-1) round-trips `Me` (null provider fields included) and `MePatch`, checks that `DELETE /me` sends no body, that the `/me` calls name the `bearerAuth` and `appCheck` schemes, and that no generated identity surface mentions Apple. `contract_devices_test.dart` (story 7-1) round-trips `DeviceToken` and checks, in the generated source text, that `registerDevice` and `unregisterDevice` POST a `DeviceToken` body to fixed paths, name both auth schemes and take no `token` URL parameter; no test yet calls them through a stub Dio adapter (deferred to story 7-3).
- Pitfall: the generated `Language` and `Currency` enums decode an unknown value to `unknownDefaultOpenApi`. Never send that value back in a `MePatch` (story 4-5 `UserSession`).
- Image schema is `CdnImage` (not `Image`, which would clash with Flutter's widget).
- The app depends on it by path (`pubspec.yaml`) and uses it only through `lib/core/api/simian_client.dart` (story 1-6).
- CI job `api-client` (story 12-3) runs `generate.sh`, fails when the committed client differs from the YAML, and runs `dart test`; the orchestrator's `tests` gate does not. Re-run both yourself after a contract change. `dart analyze` reports 2 warnings in generated code (an unused import); leave them.
- Tests are named with the acceptance criterion ids they cover.
