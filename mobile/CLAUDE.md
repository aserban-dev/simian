# mobile

The Flutter app (iOS and Android). Flutter is pinned in `.fvmrc` (3.35.7); packages are pinned by `pubspec.lock`. Run every command from `mobile/`.

## Commands

- Get packages: `flutter pub get`
- Format check: `dart format --set-exit-if-changed .` (C-M1)
- Analyze: `flutter analyze` (expected: no issues)
- Test: `flutter test` (in-memory Drift, no network, T-3)
- Regenerate code after changing Drift tables: `dart run build_runner build --delete-conflicting-outputs`
- Regenerate localisations after changing ARB files: `flutter gen-l10n`
- Build Android: `flutter build apk --debug --flavor dev --dart-define-from-file=config/dev.json`
- Build iOS: `flutter build ios --debug --no-codesign --flavor dev --dart-define-from-file=config/dev.json`
- Run: `flutter run --flavor dev --dart-define-from-file=config/dev.json`

Replace `dev` with `staging` or `prod`. The flavor and the config file must name the same environment; the app fails at startup otherwise.

## Known pitfalls

- Always pass `--flavor`. The base iOS `Debug`/`Release`/`Profile` configurations and the `Runner` scheme are unflavored and use the prod bundle id; a build without a flavor has an empty display name and fails at startup.
- Release builds of every flavor still use the debug signing config, and only the debug and profile Android manifests declare `INTERNET`. Both are deferred to later stories (1-3/1-6 and a release story).
- Only the `dev` flavor has been built on each platform; `staging` and `prod` builds are not yet verified.
- No gate or CI runs `flutter analyze` or `flutter test` yet. Run them yourself before you push.
- On a UTC host, the `formatDeliveryWindow` tests cannot detect a missing `toLocal()`. After changing time-zone code, also run them with a non-UTC zone, for example `TZ=America/Los_Angeles flutter test test/core/delivery`. Tests that format dates must first call `initializeDateFormatting()` (from `package:intl/date_symbol_data_local.dart`).

## Flavors and config (AD-1)

- Flavors `dev`, `staging`, `prod`: Android product flavors (dimension `env`) in `android/app/build.gradle.kts`; iOS schemes of the same names with configurations `{Debug,Release,Profile}-<env>` and `ios/Flutter/<Config>-<env>.xcconfig`. Each flavor has its own bundle id and app name.
- Environment values live only in `config/<env>.json` (`SIMIAN_ENV`, `SIMIAN_API_BASE_URL`, `SIMIAN_CDN_BASE_URL`) and are read by `lib/core/config/app_config.dart`. Never put a config value or a secret in `lib/` (C-4); a test fails if one appears.
- Adding a config key: add it to all three files and to `AppConfig`; the config test checks the key sets match.

## Layout rules

- `lib/main.dart` bootstraps (config, `ProviderScope`); `lib/app.dart` is the `MaterialApp.router`.
- `lib/core/`: `api` (API base URL; wraps the generated client from story 1.3), `config`, `delivery` (see below), `errors` (`AppErrorCode`, AD-12), `l10n` (ARB files and generated `AppLocalizations`), `router` (`go_router`, four-tab `StatefulShellRoute`), `store` (Drift), `ui/adaptive` (bottom bar below 840 dp, rail at 840 dp and above).
- `lib/core/ui/theme/`: the one theme (story 1.7). `SimianPalette` (a `ThemeExtension`, light and dark) holds the DESIGN.md colour tokens by name; `simian_tokens.dart` holds spacing, radii and shadows; `SimianTheme.light()/dark()` builds `ThemeData` (`ThemeMode.system`, no in-app switch). Change a token in DESIGN.md (`_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/`) and here together: a test compares them. Every text/background pair is in `SimianPalette.textPairs`, and a test requires WCAG 2.x contrast of at least 4.5:1 in both themes. Text roles set only family and weight (display/title Fredoka, body/label/meta Nunito, `textTheme.price` Nunito 800 tabular); never hard-code a font size. Read colours with `context.palette`.
- Fonts are bundled from `assets/fonts/<family>/` (static instances; `OFL.txt` and `SOURCE.md` with origin and sha256 beside them), never fetched at runtime (no `google_fonts`). A new TTF must be declared in `pubspec.yaml` and listed in its `SOURCE.md`; a test checks both.
- `assets/brand/`: `peek.svg` source artwork and `README.md` (OD-1: Peek). `lib/core/ui/brand/simian_logo.dart` draws it with a `CustomPainter` and a localised label.
- `lib/core/ui/adaptive/`: `usesCupertino(context)` (iOS and macOS from `Theme.of(context).platform`), `AdaptiveSwitch`, `AdaptiveProgressIndicator`; the shell's bottom bar is a `CupertinoTabBar` on iOS and a `NavigationBar` elsewhere. Use these instead of picking a platform widget in a feature.
- `lib/core/delivery/` (story 6-1, AD-8, ADR 0033): pure Dart functions with no clock, UI, network or storage.
  - `stageAt(DeliveryTimestamps, now)` returns a `DeliveryStage`. A boundary instant belongs to the later stage.
  - `positionAt(origin, destination, shippedAt, deliveredAt, now)` returns a `GeoPoint` on a straight line, using `elapsedFraction` clamped to [0, 1].
  - `formatDeliveryWindow(outForDeliveryAt, deliveredAt, locale)` formats in the device time zone (`toLocal()`), for example `Tue 8 – Wed 9 Dec`.
  - Always pass `now` in; never call `DateTime.now()` here (T-5). Invalid or out-of-order timestamps throw `ArgumentError` and are never coerced (C-7). Stage labels and copy belong to the feature UI (story 6-2), not here.
- Features go in `lib/features/<feature>/{data,domain,ui}`; a feature never imports another feature's `data` or `ui`.
- State is Riverpod; navigation is `go_router` only.
- Only `lib/core/store` defines Drift tables. Each table belongs to the `catalogue` or `user` scope in `AppDatabase.tableScopes`; `clearScope(StoreScope.user)` leaves the catalogue intact.
- Every user-facing string comes from `AppLocalizations` (`app_en.arb` is the template, `app_es.arb` Spanish, English fallback). A test fails on a string literal passed to `Text` or a user-facing named parameter.
- Generated files (`*.g.dart`, `lib/core/l10n/app_localizations*.dart`) are committed and never edited by hand.
- Tests are named with the acceptance criterion ids they cover.
