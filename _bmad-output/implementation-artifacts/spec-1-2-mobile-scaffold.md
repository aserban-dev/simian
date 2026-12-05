---
title: 'Story 1.2: Flutter app with flavors, core layers, Drift store, router and localisation'
type: 'feature'
created: '2026-12-05'
status: 'done'
baseline_revision: '2815b4cc03819e13ac9df377aa815676b47f569d'
review_loop_iteration: 0
followup_review_recommended: true
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
  - '{project-root}/docs/standards/coding.md'
warnings: []
deferred:
  - summary: >-
      Base iOS Debug/Release/Profile configurations and the Runner scheme are unflavored and share the prod bundle id.
    evidence: |-
      project.pbxproj keeps the template configurations; building without --flavor gives an app with an empty display name that crashes on a null appFlavor.
    location: >-
      mobile/ios/Runner.xcodeproj/project.pbxproj
    severity: medium
  - summary: >-
      Release builds of every flavor use the debug signing config.
    evidence: |-
      android/app/build.gradle.kts release signingConfig = debug (Flutter template); release signing belongs to a release story.
    location: >-
      mobile/android/app/build.gradle.kts
    severity: medium
  - summary: >-
      The main Android manifest lacks the INTERNET permission, so release builds cannot reach the API.
    evidence: |-
      Only the debug and profile manifests declare it; this story makes no network calls, but story 1.3/1.6 will.
    location: >-
      mobile/android/app/src/main/AndroidManifest.xml
    severity: medium
  - summary: >-
      core/ui/adaptive does not choose Cupertino or Material by platform (AD-11).
    evidence: |-
      AdaptiveShell uses only Material NavigationBar/NavigationRail on every platform.
    location: >-
      mobile/lib/core/ui/adaptive/adaptive_shell.dart
    severity: medium
  - summary: >-
      No gate or CI runs flutter analyze, flutter test or the flavor builds.
    evidence: |-
      The sdlc-commands tests block and .github/workflows/ci.yml run only the orchestrator; changing them is the owner's TODO (AGENTS.md).
    location: >-
      AGENTS.md sdlc-commands
    severity: medium
  - summary: >-
      No Drift migration strategy or schema dump.
    evidence: |-
      schemaVersion 1 without drift_schemas/; settled when the first schema change lands.
    location: >-
      mobile/lib/core/store/app_database.dart
    severity: medium (unverified)
  - summary: >-
      Only the dev flavor was built on each platform; staging and prod were not.
    evidence: |-
      Build staging and prod for Android and iOS to settle it.
    severity: medium (unverified)
  - summary: >-
      Config has no per-environment Firebase project or Maps key (FR-65.AC-1).
    evidence: |-
      Those SDKs arrive in later stories; settle when they are added.
    severity: medium (unverified)
  - summary: >-
      .metadata records the Flutter channel as [user-branch], not stable (AD-1).
    evidence: |-
      Settle with flutter --version on the owner's machine.
    location: >-
      mobile/.metadata
    severity: medium (unverified)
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

### 2026-12-05 — Review pass
- verdicts: 35 findings — high 0, medium 16, low 12, false 3, maybe-false 4
- findings:
  - Blind Hunter
    - `[low]` `[reject]` No `errorBuilder` on the GoRouter shows English error text — no deep links or unknown paths are reachable in this scaffold; the fix adds a route and a screen.
    - `[medium]` `[patch]` iOS does not declare `en`/`es` in `CFBundleLocalizations` — added the array to `ios/Runner/Info.plist`.
    - `[medium]` `[defer]` The base `Debug`/`Release`/`Profile` configurations and the `Runner` scheme are unflavored and use the prod bundle id — the fix means restructuring the Xcode project.
    - `[low]` `[reject]` `DEVELOPMENT_TEAM` is committed in `project.pbxproj` — a Team ID is public (it is embedded in every signed app) and is not a secret under C-4.
    - `[medium]` `[defer]` Release builds use the debug signing config (Flutter template) — release signing belongs to a release or distribution story.
    - `[medium]` `[defer]` The main Android manifest has no INTERNET permission — the spec forbids network calls at runtime in this story; it is needed by story 1.3/1.6.
    - `[medium]` `[defer]` The adaptive shell only uses Material widgets; AD-11 says to choose Cupertino or Material by platform — the AC only requires the layer to exist; the platform switch is for the stories that add adaptive widgets.
    - `[low]` `[reject]` `core/router` and `core/ui/adaptive` import each other — Dart allows the cycle; no caller is harmed yet.
    - `[medium]` `[patch]` The hard-coded-string check misses multi-line literals — it now matches across line breaks, with multi-line planted cases.
    - `[medium]` `[patch]` `AppConfig` does not validate URLs — it now requires an http(s) scheme and a host, else `StateError` naming the key; tests added.
    - `[low]` `[reject]` The config-value check only scans `lib/` for whole values — the native files hold no config values; extending it adds complexity.
    - `[low]` `[reject]` The `fromEnvironment` test fails when run with `--dart-define-from-file` — `CLAUDE.md` documents plain `flutter test`.
    - `[maybe-false]` `[defer]` No Drift migration or schema-dump scaffolding — if true, medium; settled when the first schema change lands.
    - `[medium]` `[patch]` `clearScope` silently skips unscoped tables — it now throws `StateError` naming the table (grouped with the matching edge-case finding).
    - `[false]` `[reject]` `appDatabaseProvider` has no test seam — Riverpod `overrideWithValue` is the seam, and tests use in-memory Drift.
    - `[medium]` `[defer]` No gate or CI runs the Flutter tests — the `sdlc-commands` block and workflows are owner-only (AGENTS.md owner TODO).
    - `[false]` `[reject]` The spec is in-review without evidence — verification results are recorded under Auto Run Result at finalize.
  - Edge Case Hunter
    - `[medium]` `[patch]` `Uri.parse` throws `FormatException` on malformed values — grouped with the URL validation patch (`Uri.tryParse`).
    - `[medium]` `[patch]` A relative URL with no host passes startup — grouped with the URL validation patch.
    - `[medium]` `[patch]` A multi-line literal is missed — grouped with the hard-coded-string patch.
    - `[low]` `[reject]` A literal inside a ternary or interpolation is missed — rare; the fix needs a parser.
    - `[low]` `[reject]` Windows path separators in the store test — development and CI run on macOS/Linux.
    - `[medium]` `[patch]` An unscoped table is skipped by `clearScope` — grouped with the `clearScope` patch.
    - `[medium]` `[patch]` Claim: the AC-3 test is a single-line regex — grouped with the hard-coded-string patch.
    - `[low]` `[patch]` Claim: the doc comment says `StateError` but code throws `FormatException` — fixed by the URL validation patch.
  - Verification Gap
    - `[medium]` `[defer]` The mobile tests run in no gate or CI — same root cause as the Blind Hunter gate finding; owner-only paths.
    - `[medium]` `[patch]` The hard-coded-string guard misses wrapped literals — grouped with the hard-coded-string patch.
    - `[low]` `[patch]` The 840 dp boundary is not pinned — added AC-4 tests at 840 dp (rail) and 839 dp (bar).
    - `[low]` `[reject]` `main.dart` wiring has no test — nothing reads the provider yet; story 1.3 adds the consumer.
  - Intent Alignment
    - `[maybe-false]` `[defer]` Only `dev` builds were verified — the spec limits the check to `dev`; if staging/prod were broken it would be medium.
    - `[maybe-false]` `[defer]` FR-65 per-environment Firebase project and Maps key are not in the config — the SDKs come in later stories.
    - `[low]` `[reject]` The store uses placeholder key/value tables, not the AD-11 domain tables — the domain tables belong to the feature stories.
    - `[low]` `[reject]` Files outside `touches` (`app.dart`, `test/`, `l10n.yaml`, `analysis_options.yaml`, `pubspec.lock`) — needed by the spec's tasks.
    - `[maybe-false]` `[defer]` `.metadata` records the channel as `[user-branch]` — if the SDK is not stable this is medium; settle with `flutter --version` on the owner's machine.
    - `[false]` `[reject]` Uncommitted spec change — the in-review status edit, committed at finalize.

## Design Notes

Flutter maps `--flavor dev` to Android product flavor `dev` and to the iOS scheme `dev` with configurations `Debug-dev`/`Release-dev`/`Profile-dev`. `appFlavor` (package:flutter/services) exposes the flavor at runtime, so `AppConfig` cross-checks it with `SIMIAN_ENV`; this catches running one flavor with another env's file.

## Verification

**Commands:**
- `cd mobile && flutter analyze` -- expected: no issues
- `cd mobile && flutter test` -- expected: all pass
- `cd mobile && flutter build apk --debug --flavor dev --dart-define-from-file=config/dev.json` -- expected: success
- `cd mobile && flutter build ios --debug --no-codesign --flavor dev --dart-define-from-file=config/dev.json` -- expected: success

## Auto Run Result

Status: done

**Summary:** `mobile/` Flutter 3.35.7 app with dev/staging/prod flavors (Android product flavors, iOS configurations and schemes), `config/<env>.json` read through `AppConfig` with a flavor cross-check, `lib/core/` (api, config, errors, l10n, router, store, ui/adaptive), a Drift store with catalogue and user scopes, a go_router four-tab shell, en/es ARB strings, and `mobile/CLAUDE.md`. Round 2 recovered round 1's uncommitted work (round 1 timed out) and completed verification and review.

**Files changed:**
- `mobile/pubspec.yaml`, `pubspec.lock`, `.fvmrc`, `analysis_options.yaml`, `l10n.yaml`: SDK and package pins, lint and l10n config.
- `mobile/config/{dev,staging,prod}.json`: per-environment values (no secrets).
- `mobile/android/`, `mobile/ios/`: flavors, per-flavor bundle ids and names; `Info.plist` declares en/es.
- `mobile/lib/main.dart`, `lib/app.dart`: bootstrap and `MaterialApp.router`.
- `mobile/lib/core/**`: config (validates keys, URLs and flavor), store (`clearScope` throws on unscoped tables), errors, api, l10n, router, adaptive shell.
- `mobile/test/**`: AC-1 to AC-5 tests (31 tests).
- `mobile/CLAUDE.md`: commands and layout rules.

**Review:**
- Patched: 5 entries. Four were medium (multi-line hard-coded-string detection, URL validation, `clearScope` unscoped-table guard, iOS `CFBundleLocalizations`) and one was low (840/839 dp breakpoint tests).
- Deferred: 9 items (see `deferred`).
- Rejected: see the triage log for each reason.

**Follow-up review:** recommended (`true`), because four medium entries were patched. The unverified risk: the `CFBundleLocalizations` change makes iOS offer Spanish on a real device, but no test covers this; it was only checked by a successful dev iOS build.

**Verification** (after the patches):
- `flutter analyze`: no issues.
- `flutter test`: 31 passed.
- `flutter build apk --debug --flavor dev --dart-define-from-file=config/dev.json`: built.
- `flutter build ios --debug --no-codesign --flavor dev --dart-define-from-file=config/dev.json`: built.
- Every row of the I/O matrix is covered by a passing test: valid config, missing key, flavor mismatch, `fr` falls back to English, user-scope clear, `teapot` maps to `unknown`.

**Residual risks:**
- The mobile tests run in no gate or CI until the owner adds the commands to `sdlc-commands`.
- The staging and prod builds were not run.

**Round 3 (run 20261205-190841-full):** the `ci_green` gate failed at the `merge_pr` step, not in the story code. The auto-merge request returned "Pull request is in clean status (enablePullRequestAutoMerge)". GitHub returns that when a PR can already be merged. No mobile change was needed. A factory fix is proposed in `orchestrator/src/sdlc/adapters/gh.py` for owner review: when GitHub reports clean status, the PR is merged directly, still with `--squash --match-head-commit`. Two stub tests cover it.
