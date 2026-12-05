---
title: 'Story 1.2: Flutter app with flavors, core layers, Drift store, router and localisation'
type: 'feature'
created: '2026-12-05'
status: 'in-progress'
baseline_revision: '2815b4cc03819e13ac9df377aa815676b47f569d'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
  - '{project-root}/docs/standards/coding.md'
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** There is no mobile app yet; every later mobile story (1.6, 1.7, 2.6, 3.x, 4.x) needs one structure to plug into: flavors per environment, `core/` layers, one Drift store with two scopes, `go_router` + Riverpod, and ARB-only strings.

**Approach:** Create `mobile/` with `flutter create`, add Android product flavors and iOS build configurations/schemes `dev`/`staging`/`prod`, read environment values only from `config/<env>.json` via `--dart-define-from-file`, and build a minimal `lib/core/` (api, store, config, errors, l10n, ui/adaptive, router) with a four-tab shell, each piece covered by a test.

## Boundaries & Constraints

**Always:** Flutter stable pinned in `mobile/.fvmrc` (the installed stable, 3.35.7) and packages pinned in `pubspec.lock`, resolved to the newest versions compatible with that SDK. Config values are read with `String.fromEnvironment` with no fallback value; a missing key or a flavor/env mismatch fails at startup. Every user-facing Dart string comes from `AppLocalizations` (English template, Spanish, English fallback). Only `core/store` defines Drift tables; the `user` scope is clearable without touching `catalogue`. Tests use in-memory Drift and contact nothing (T-3).

**Never:** No secrets or API keys in config files (C-4); no Firebase, Maps or other SDK; no generated API client (story 1.3); no theme tokens (story 1.7); no feature screens beyond placeholder tab bodies (story 1.6); no network call at runtime.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Valid config | defines from `config/dev.json`, flavor `dev` | `AppConfig(env: dev, apiBaseUrl, cdnBaseUrl)` | none |
| Missing key | `SIMIAN_API_BASE_URL` empty | startup fails | `StateError` naming the key |
| Flavor mismatch | flavor `prod`, `SIMIAN_ENV=dev` | startup fails | `StateError` naming both |
| Unknown locale | device locale `fr` | English strings | fallback to `en` |
| Clear user scope | rows in both scopes | user rows gone, catalogue rows kept | none |
| Unknown error code | problem `code: "teapot"` | `AppErrorCode.unknown` | none |

</intent-contract>

## Code Map

- `docs/standards/coding.md` -- C-1, C-4, C-10, C-11; stack sections still TBD, so `mobile/CLAUDE.md` records the commands.
- `_bmad-output/planning-artifacts/architecture/architecture-simian-2026-12-05/ARCHITECTURE-SPINE.md` -- AD-1 (flavors), AD-11 (Drift scopes, ARB, adaptive), AD-12 (error code enum), Structural Seed (`mobile/` layout).
- `AGENTS.md` `sdlc-commands` block -- runs only the orchestrator tests; adding Flutter commands is the owner's TODO (not this story).
- No existing `mobile/` code: greenfield.

## Tasks & Acceptance

**Execution:**
- `mobile/` -- `flutter create --org app.simian --project-name simian --platforms ios,android`; keep only what is needed -- base project.
- `mobile/.fvmrc`, `mobile/pubspec.yaml`, `mobile/pubspec.lock` -- pin Flutter; add flutter_riverpod, go_router, drift, drift_flutter, flutter_localizations, intl; dev: drift_dev, build_runner -- AC-5.
- `mobile/config/{dev,staging,prod}.json` -- `SIMIAN_ENV`, `SIMIAN_API_BASE_URL`, `SIMIAN_CDN_BASE_URL` -- AC-1.
- `mobile/android/app/build.gradle.kts` -- flavor dimension `env`, flavors with `applicationIdSuffix` and app name -- AC-1.
- `mobile/ios/` -- build configurations `{Debug,Release,Profile}-{dev,staging,prod}`, shared schemes `dev`/`staging`/`prod`, per-flavor bundle id and display name, Podfile mapping -- AC-1.
- `mobile/lib/core/config/app_config.dart` -- parse defines, validate against `appFlavor` -- AC-1.
- `mobile/lib/core/store/` -- `AppDatabase` with `catalogue` (`config_entries`) and `user` (`user_entries`) scope tables, `clearScope` -- AC-2.
- `mobile/lib/core/{api,errors}/` -- API base URL provider; `AppErrorCode` enum with AD-12 codes, `offline`, `unreachable`, `unknown` -- AC-2.
- `mobile/lib/core/l10n/` + `mobile/l10n.yaml` -- ARB en/es, generated `AppLocalizations` -- AC-3.
- `mobile/lib/core/router/`, `mobile/lib/core/ui/adaptive/` -- `go_router` `StatefulShellRoute` with four branches; bottom bar below 840 dp, rail at ≥ 840 dp -- AC-2, AC-4.
- `mobile/lib/main.dart` -- bootstrap: config, `ProviderScope`, `MaterialApp.router` -- AC-1, AC-2.
- `mobile/test/` -- tests named with AC ids -- T-1.
- `mobile/CLAUDE.md` -- commands and layout rules -- AC-5.

**Acceptance Criteria:**
- Given each `config/<env>.json`, when the config test runs, then all files have the same keys, `SIMIAN_ENV` equals the file name, no value repeats across envs, and no config value appears in `lib/` (AC-1).
- Given `flutter build apk --flavor <env> --dart-define-from-file=config/<env>.json` and `flutter build ios --flavor <env> --no-codesign ...`, when run, then they succeed (AC-1, checked for `dev` on each platform locally).
- Given the store, when the user scope is cleared, then catalogue rows remain (AC-2).
- Given `lib/`, when the hard-coded-string test runs, then no string literal is passed to `Text` or a user-facing named parameter; a planted violation is detected (AC-3).
- Given locale `es`, the tabs read Tienda/Cesta/Pedidos/Perfil; given `fr`, English (AC-3).
- Given the app, when pumped, then four tabs Shop, Basket, Orders, Profile show and tapping one switches branch; at 1000 dp width a `NavigationRail` shows (AC-4).
- Given `mobile/CLAUDE.md`, then it lists build, analyze and test commands; `.fvmrc` and `pubspec.lock` exist (AC-5).

## Spec Change Log

## Review Triage Log

## Design Notes

Flutter maps `--flavor dev` to Android product flavor `dev` and to the iOS scheme `dev` with configurations `Debug-dev`/`Release-dev`/`Profile-dev`. `appFlavor` (package:flutter/services) exposes the flavor at runtime, so `AppConfig` cross-checks it with `SIMIAN_ENV`; this catches running one flavor with another env's file.

## Verification

**Commands:**
- `cd mobile && flutter analyze` -- expected: no issues
- `cd mobile && flutter test` -- expected: all pass
- `cd mobile && flutter build apk --debug --flavor dev --dart-define-from-file=config/dev.json` -- expected: success
- `cd mobile && flutter build ios --debug --no-codesign --flavor dev --dart-define-from-file=config/dev.json` -- expected: success
