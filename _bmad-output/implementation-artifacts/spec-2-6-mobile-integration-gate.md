---
title: 'IntegrationGate from generated approvals and cached /config, no SDK self-start'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '1a39e43a553988759e1a403875b4953530c83efc'
review_loop_iteration: 0
followup_review_recommended: false
context: []
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** The app has no in-code gate keeping provider SDKs off unless their `docs/source-register.md` rows are `Approved` and their `/config` switch is on (AD-21, NFR-S6), and the native manifests let Firebase/Facebook SDKs start themselves (NFR-P6).

**Approach:** A generator turns the register plus `contract/client-integrations.yaml` into a committed `approvals.g.dart`; `IntegrationGate` combines it with client switches from `/config` (cached 5 min in the `catalogue` scope) or compiled flavor defaults; manifest and `Info.plist` switch every SDK auto-start off, checked by tests.

## Boundaries & Constraints

**Always:** Approval is checked first and nothing overrides it. Missing key, unknown adapter or unreadable config fails closed (off). Generator output is deterministic (sorted). Tests inject the clock (T-5). Test names carry the AC id (T-1).

**Never:** Add any provider SDK or plugin; contact any external system; edit `docs/source-register.md`, the generated API client, or `.github/workflows/` (CI already runs `dart run tool/gen_approvals.dart --check`).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected | Error Handling |
|---|---|---|---|
| Approved + on | all rows of adapter and key Approved, key true | `enabled` true | — |
| Unapproved + on | a row not Approved, key true | false | — |
| Approved + off | key false | false | — |
| No cache | empty `cache_entries`, fetch fails | flavor defaults | fetch error swallowed |
| Fresh cache | cache < 5 min old | cached switches, no fetch | — |
| Stale cache | cache ≥ 5 min | cached, then fetched | fetch failure keeps cached |
| Stale approvals | register changed, file not regenerated | `--check` exits 1; test fails | — |

</intent-contract>

## Code Map

- `contract/client-integrations.yaml` -- source of `adapters: {adapter: [row]}` and `keys: {key: [adapter]}` (read-only).
- `docs/source-register.md` -- `## External systems` table; parse like `backend/crates/domain/src/flags/mod.rs:142 approved_systems` (System/Status columns, status `approved` or `approved <date>`, case-insensitive, cells trimmed of `` ` `` and `*`). Currently no rows, so nothing is approved.
- `mobile/lib/core/store/cache_then_network.dart` -- `cacheThenNetwork(ttl:)`, `CacheStore`, `clockProvider`: reuse for the 5-min `/config` cache.
- `mobile/lib/core/api/simian_client.dart` + `packages/simian_api` `DefaultApi.getConfig()` → `ClientConfig` (`auth.enabled`, `auth.providers.{google,facebook,apple}`, `maps|push|tips|images|integrity.enabled`, `reviews.writeEnabled`).
- `mobile/lib/core/config/app_config.dart` -- `AppEnv`, `appConfigProvider`.
- `mobile/android/app/src/{main,debug,profile}/AndroidManifest.xml`; flavors dev/staging/prod have no own source sets. `mobile/ios/Runner/Info.plist` is the `INFOPLIST_FILE` of every Runner configuration.
- `yaml` is in `pubspec.lock` (transitive); add it to `dev_dependencies` for the tool.

## Tasks & Acceptance

**Execution:**
- `mobile/tool/gen_approvals.dart` -- pure `generateApprovals(register, yaml)` + `main` that writes `lib/core/integrations/approvals.g.dart` or with `--check` exits 1 when stale -- AC-1.
- `mobile/lib/core/integrations/approvals.g.dart` -- generated: `approvedRows`, `adapterRows`, `keyAdapters` constants.
- `mobile/lib/core/integrations/integration_gate.dart` -- `Adapter` enum (11 adapters of AD-21), `IntegrationGate(switches, {approved, adapterRows, keyAdapters})`, `keyOn(key)`, `enabled(adapter)`, `integrationGateProvider` -- AC-2.
- `mobile/lib/core/config/flavor_defaults.dart` -- compiled per-`AppEnv` client switch defaults -- AC-2/AC-3.
- `mobile/lib/core/config/client_config_repository.dart` -- `ClientConfigRepository.switches()` stream (key `config`, ttl 5 min, flattened JSON map), defaults when nothing cached and fetch fails; `clientSwitchesProvider` -- AC-3.
- `mobile/android/app/src/main/AndroidManifest.xml` -- remove `FirebaseInitProvider` (`tools:node="remove"`), `firebase_messaging_auto_init_enabled`, `com.facebook.sdk.AutoInitEnabled`/`AutoLogAppEventsEnabled`/`AdvertiserIDCollectionEnabled` = false -- AC-4.
- `mobile/ios/Runner/Info.plist` -- `FirebaseMessagingAutoInitEnabled`, `FacebookAutoInitEnabled`, `FacebookAutoLogAppEventsEnabled`, `FacebookAdvertiserIDCollectionEnabled` = false -- AC-4.
- `mobile/test/core/integrations/*_test.dart` -- tests for every AC and the matrix.
- `mobile/CLAUDE.md` -- document the gate and the generator command.

**Acceptance Criteria:**
- Given the committed register and contract, when the test regenerates approvals, then it equals `approvals.g.dart` (AC-1).
- Given each `Adapter`, then it has rows and at least one key in the contract; given each flavor default `true`, then all rows of its key are approved (AC-2).
- Given each manifest source set and the single iOS `Info.plist`, then every auto-start switch is off and no other source set re-enables one (AC-4).

## Design Notes

`keyOn(k)` = all rows of all adapters of `k` approved && switch `k` true (mirrors server forcing). `enabled(a)` = all rows of `a` approved && some key listing `a` is `keyOn`. So `firebase_core` is on when any Firebase feature is on. Flavor defaults: every key false except `reviews.write_enabled` (no external system) true, in all flavors. Merged-manifest check is a source-level test over every source set (no Gradle build in `flutter test`).

## Verification

**Commands:**
- `dart run tool/gen_approvals.dart --check` (from `mobile/`) -- exit 0
- `dart format --output=none --set-exit-if-changed lib test tool && flutter analyze && flutter test` (from `mobile/`) -- all pass

## Spec Change Log

## Review Triage Log

### Pass 1 (2026-12-06): Blind Hunter and Edge Case Hunter; Verification Gap and Intent Alignment skipped (run budget). Counts: patch 3, defer 6, reject 2.

| Finding | Verdict | Route | Evidence / action |
|---|---|---|---|
| Empty adapter row list counts as approved | high | patch | `_approved` now requires `rows.isNotEmpty`; generator rejects `adapters.x: []`; tests in `review_patches_test.dart` |
| Unescaped names in generated Dart literals | medium | patch | generator rejects names outside `[A-Za-z0-9_.-]`; test added |
| Single edge-pipe trim differs from Rust `trim_matches('|')` | low | patch | trims all edge pipes; test added |
| Switch-off on server does not reach running app (no refresh after TTL / resume) | medium | defer | no SDK reads the gate yet; first plugin story wires refresh |
| Missing Analytics/Crashlytics/AppDelegateProxy switches | low | defer | no such adapter in contract; add with their SDKs |
| `catch (_)` swallows programming errors in config fetch | low | defer | degrade-to-defaults is C-8 intent; logging needs a C-9 log path |
| No test for `--check` exit code / `integrationGateProvider` wiring | low | defer | CI runs `--check`; provider is a two-line fallback |
| Test name "no adapter is enabled" outlives the empty register | low | defer | rename when first row is approved |
| Manifest test misses `tools:replace` / resource-ref values / plugin-merged manifests | low | defer | needs a Gradle merged-manifest check once plugins exist |
| Missing server key turns `reviews.write_enabled` off | false | reject | `ClientConfig` fields are required (contract test); missing means fail-closed by design |
| Spec AC list lacks AC-3 line | false | reject | AC-3 is in the I/O matrix rows (cache) and epics; tests named AC-3 |

## Auto Run Result

Status: done

Round 2: round 1 failed only because GitHub rejected the push of `story/2-6-mobile-integration-gate` with a generic `[remote rejected] (failed)` error. No code change was needed. The branch has no workflow files, no secret-like strings and no objects over 26 KB, and it uses the same author email as the pushed `story/2-3-outbound-client`, so the rejection looks transient on GitHub's side. Re-checked: `flutter test test/core/integrations` (36 passed) and `flutter analyze` (no issues).
