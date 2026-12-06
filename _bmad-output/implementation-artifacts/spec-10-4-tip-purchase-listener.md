---
title: 'StoreKit 2 and Play Billing adapters with a launch-time purchase listener'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '41f555a1ecc56f49cb53c73b9e35692d74370af4'
review_loop_iteration: 0
followup_review_recommended: true
context: ['{project-root}/mobile/CLAUDE.md', '{project-root}/_bmad-output/implementation-artifacts/epic-10-context.md']
warnings: []
deferred:
  - summary: >-
      The store adapters have no unit tests and no injection seam.
    evidence: |-
      googleTipStore and appleTipStore use InAppPurchase.instance directly, so the consume-non-ok throw and the status routing are untested.
    location: >-
      mobile/lib/core/integrations/tips_google/google_tip_store.dart
    severity: medium
  - summary: >-
      Story 10-5 must define the outcome consumer and the failure retry.
    evidence: |-
      outcomes is single-subscription, so a second listen throws. A failed finish emits nothing and waits for redelivery.
    location: >-
      mobile/lib/features/tip/data/tip_purchase_listener.dart
    severity: medium (unverified)
  - summary: >-
      Native In-App Purchase setup and doc notes are missing.
    evidence: |-
      There is no iOS In-App Purchase capability. mobile/CLAUDE.md does not note that tips stay off until the app_store_billing and google_play_billing register rows exist and are Approved; the rows are absent today.
    severity: low
---

<intent-contract>

## Intent

**Problem:** Tips are real store payments. A completed tip that is never finished (iOS) or consumed (Android) is refunded or replayed, and a tip that is thanked twice is a visible bug. Nothing in the app listens to store transactions today.

**Approach:** Add the `in_app_purchase` SDK, a platform-neutral `TipPurchaseListener` in `features/tip/data/` that completes each tip and then emits one thank-you, two thin store adapters (StoreKit 2 finish, Play Billing consume) in `core/integrations/tips_*`, and start the listener in `main()` before `runApp`, behind the AD-21 `IntegrationGate`.

## Boundaries & Constraints

**Always:** Product IDs are the constants `simian.tip.3`, `simian.tip.5`, `simian.tip.10` in code, identical for every flavor. The store SDK is touched only when `IntegrationGate.enabled(tipsApple|tipsGoogle)` is true (fail closed; `tips.enabled` defaults false). A purchase is thanked only after the adapter finished/consumed it successfully; a transaction id is thanked at most once per process; if finishing fails nothing is thanked and the store redelivers it on a later launch. Outcomes go to a single-subscription stream so a thank-you produced before the UI exists is buffered for story 10-5.

**Never:** No API call, no Drift table, no shared preferences or files for tips (FR-51). `features/tip` never imports `simian_api` or `core/api`. No tip UI (story 10-5). No `buyConsumable` call yet (10-5); Android purchases are bought with `autoConsume: false` later, so consumption happens only in the listener. No edits to `docs/source-register.md`.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Purchased | `purchased` tip, id T1 | finish(T1), then `TipThanked` once | -- |
| Redelivered | T1 delivered again (same or next batch) | no second finish, no second thank | -- |
| Restored-at-launch / Ask to Buy approved | `pending` then later `purchased` T2 | `TipPending`, later finish + `TipThanked` | -- |
| Finish fails | finish(T3) throws | no thank, T3 not marked handled | `TipFailed` not emitted; retried on redelivery |
| Error | `error` | complete if `pendingCompletePurchase`; `TipFailed` | -- |
| Canceled | `canceled` | complete if `pendingCompletePurchase`; no event | -- |
| Unknown product | product id not a tip | ignored, not finished | -- |
| Gate closed | `tips.enabled` false or rows not Approved | store stream never subscribed | -- |

</intent-contract>

## Code Map

- `mobile/lib/main.dart` -- bootstrap; today builds `ProviderScope(overrides: [appConfigProvider...])`. Switch to a `ProviderContainer` + `UncontrolledProviderScope` so the listener starts before `runApp`.
- `mobile/lib/core/integrations/integration_gate.dart` -- `Adapter.tipsApple`, `Adapter.tipsGoogle`, `integrationGateProvider` (reads `clientSwitchesProvider`, else `flavorDefaults`). Reuse; read-only.
- `mobile/lib/core/config/flavor_defaults.dart:18` -- `'tips.enabled': false`.
- `contract/client-integrations.yaml` -- `tips_apple: [app_store_billing]`, `tips_google: [google_play_billing]`; `tips.enabled: [tips_apple, tips_google]`.
- `in_app_purchase` 3.2.3 / `in_app_purchase_storekit` 0.4.8+1 (`InAppPurchaseStoreKitPlatform.enableStoreKit2()`) / `in_app_purchase_android` 0.4.0+10 (`InAppPurchaseAndroidPlatformAddition.consumePurchase` -> `BillingResultWrapper.responseCode == BillingResponse.ok`).
- `mobile/test/scaffold_structure_test.dart` -- pattern for file-reading lint tests run from `mobile/`.

## Tasks & Acceptance

**Execution:**
- `mobile/pubspec.yaml` -- add `in_app_purchase`, `in_app_purchase_storekit`, `in_app_purchase_android` -- SDK (done in planning).
- `mobile/lib/features/tip/data/tip_products.dart` -- `tipProductIds` const set -- AC-3.
- `mobile/lib/features/tip/data/tip_purchase_listener.dart` -- `TipOutcome` (`TipThanked`, `TipPending`, `TipFailed`), `TipPurchaseListener(purchases, finish)` with `start()`, `outcomes`, `dispose()`; `startTipPurchaseListener(container, ...)` that watches the gate and subscribes when enabled; `tipPurchaseListenerProvider` -- AC-1, AC-2.
- `mobile/lib/core/integrations/tips_apple/apple_tip_store.dart` -- enable StoreKit 2, finish via `completePurchase` -- AC-2.
- `mobile/lib/core/integrations/tips_google/google_tip_store.dart` -- consume via platform addition; non-ok result throws -- AC-2.
- `mobile/lib/main.dart` -- start listener before `runApp` -- AC-1.
- `mobile/test/features/tip/*` -- matrix tests, gate tests, main-order test, product-id test, import lint -- AC-1..AC-4.

**Acceptance Criteria:**
- Given `main.dart`, when read, then `startTipPurchaseListener` is called before `runApp` (AC-1).
- Given the gate opens for the current platform adapter, when the listener starts, then it subscribes to the store stream; given it is closed, then it never does (AC-1, fail closed).
- Given each matrix row, then the listener behaves as specified (AC-2).
- Given `config/*.json`, then no `simian.tip` key exists, and `tipProductIds` equals the three fixed ids (AC-3).
- Given any file under `lib/features/tip/`, then it imports neither `simian_api`, `core/api`, `drift` nor `core/store` (AC-4).

## Spec Change Log

- Round 2 (review CL-1, C-8): the store calls had no timeout, so a finish that never completed kept its transaction id in `_inFlight` and dropped every redelivery for the rest of the process. `TipPurchaseListener` now wraps every finish/consume call in `tipFinishTimeout` (30 s, injectable as `finishTimeout`); a timeout is handled like a failed finish: the id is released, nothing is thanked, and the store redelivers it. The Google adapter's launch-time `restorePurchases` has its own `restoreTimeout` (30 s). New test: `C-8 a finish that never completes times out and the redelivery is finished and thanked once`.

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 33 findings — high 1, medium 9, low 15, false 3, maybe-false 5
- findings:
  - `[low]` `[reject]` Blind: no enableStoreKit2 call and storekit is not a direct dependency. Rejected: the call is deprecated because StoreKit 2 is the default in in_app_purchase_storekit 0.4.8, and pubspec.lock pins the version.
  - `[medium]` `[patch]` Blind: the listener keeps running after the gate closes (S-8 kill switch). Patched: `_maybeStart` now disposes the listener and clears the provider when the gate closes. Covered by the test "gate opening later starts once; closing stops it".
  - `[medium]` `[patch]` Blind: the fallback key `productId:null` blocks a second real tip. Patched: null or empty ids are no longer deduped. Covered by the test "empty ids are not deduped against each other".
  - `[medium]` `[defer]` Blind: the adapters have no tests and no injection seam. Deferred: a seam needs a new public parameter.
  - `[medium]` `[patch]` Blind: gate transitions are untested. Patched: test added.
  - `[maybe-false]` `[defer]` Blind: a failed finish gives the UI no signal and no in-session retry. Settles once story 10-5 defines the failure UX.
  - `[maybe-false]` `[defer]` Blind: a second listen on the single-subscription `outcomes` throws. Settles with story 10-5's consumer design.
  - `[low]` `[reject]` Blind: store stream errors are swallowed. Rejected: the app has no logger, and adding one is new surface.
  - `[low]` `[reject]` Blind: TipPending is not deduped. Rejected: a repeated status is harmless.
  - `[low]` `[reject]` Blind: the root ProviderContainer is never disposed. Rejected: it lives as long as the process.
  - `[low]` `[reject]` Blind: the main-order test is a text search. Rejected: the spec chose this check.
  - `[low]` `[defer]` Blind: the iOS IAP capability and doc notes are missing. Deferred: these are agent-context docs and native release setup.
  - `[medium]` `[patch]` Edge: an empty-string purchaseID shares one key. Patched with the same id fix.
  - `[medium]` `[patch]` Edge: a null purchaseID and transactionDate collide. Patched with the same id fix.
  - `[false]` `[reject]` Edge: when a finish already in flight fails, the dropped duplicate is lost. The failed id is not marked handled, so the next delivery is retried.
  - `[maybe-false]` `[defer]` Edge: no in-session retry after a failed consume. Story 10-5 decides.
  - `[low]` `[reject]` Edge: an unknown product is never finished. Rejected: the app sells only tips.
  - `[low]` `[reject]` Edge: when the stream completes, `started` stays true. Rejected: the SDK stream never completes.
  - `[low]` `[reject]` Edge: stream errors are dropped. Rejected: duplicates the Blind finding.
  - `[maybe-false]` `[defer]` Edge: a second listen on outcomes throws. Duplicates the Blind finding.
  - `[low]` `[reject]` Edge: the buffer is unbounded while nothing listens. Rejected: there are only a few outcomes per session.
  - `[medium]` `[patch]` Edge: the kill switch does not stop the listener. Patched with the same gate fix.
  - `[medium]` `[patch]` Edge: a storeFor throw before runApp crashes startup. Patched: wrapped in try/catch (C-8). Covered by the test "a store that fails to build does not throw".
  - `[false]` `[reject]` Edge: Android error and cancel purchases get a needless completePurchase. `_completeQuietly` returns early when `pendingCompletePurchase` is false.
  - `[high]` `[patch]` Edge: Play does not redeliver purchases made while the app was closed. Patched: the Google adapter calls `restorePurchases()` on subscribe, so unconsumed tips arrive as `restored`.
  - `[low]` `[reject]` Edge: storekit is only transitive. Rejected: duplicates the first finding.
  - `[maybe-false]` `[defer]` Edge: the main comment's claim about offline Android purchases. Now handled by restorePurchases once the gate opens.
  - `[medium]` `[patch]` Gap: no test that the gate opens after launch. Patched: test added.
  - `[medium]` `[defer]` Gap: the Play consume adapter is untested. Deferred with the seam finding.
  - `[low]` `[patch]` Gap: the same-batch dedup is untested. Patched: test "same id twice in one batch".
  - `[false]` `[reject]` Gap (other): the main-order test is textual. The layer itself says the spec asks for it.
  - `[low]` `[defer]` Intent: the real subscription waits for the gate, which is closed by default. This is fail-closed by design (AD-21); approval is the owner's decision.
  - `[low]` `[reject]` Intent: the pubspec files are outside the declared touches. Rejected: adding the SDK requires them.

## Verification

**Commands:**
- `cd mobile && dart format --output=none --set-exit-if-changed lib test` -- expected: no changes
- `cd mobile && flutter analyze` -- expected: no issues
- `cd mobile && flutter test` -- expected: all pass

## Auto Run Result

- **Summary:** I added the `in_app_purchase` SDK. A platform-neutral `TipPurchaseListener` finishes or consumes each tip, then emits one `TipThanked`. Thank-yous are deduped by transaction id within one process and buffered for story 10-5. `main()` starts the listener before `runApp` behind the AD-21 gate, which fails closed. The listener stops when the gate closes.
- **Files:**
  - `mobile/lib/main.dart`: a ProviderContainer plus UncontrolledProviderScope, and the listener starts before runApp.
  - `mobile/lib/features/tip/data/tip_products.dart`: the fixed product ids.
  - `mobile/lib/features/tip/data/tip_purchase_listener.dart`: the listener, its outcomes and the gate wiring.
  - `mobile/lib/core/integrations/tips_apple/apple_tip_store.dart`: StoreKit 2 finish.
  - `mobile/lib/core/integrations/tips_google/google_tip_store.dart`: Play consume, plus restorePurchases on subscribe.
  - `mobile/pubspec.yaml` and `pubspec.lock`: the SDK dependencies.
  - `mobile/test/features/tip/tip_purchase_listener_test.dart`: 18 tests.
- **Review:** 33 findings: 10 patched (1 high, 8 medium, 1 low), 9 deferred and 14 rejected. Each one's reason is in the triage log.
- **Follow-up review recommended:** true. A high finding was patched: the Play restorePurchases path has never run against a real billing client.
- **Verification:**
  - `dart format --set-exit-if-changed lib test`: clean.
  - `flutter analyze`: no issues.
  - `flutter test`: 350 passed.
- **Residual risks:**
  - No Gradle, CocoaPods or device run.
  - The billing register rows are absent, so tips stay off.
  - The gate starts closed until /config resolves, so the store subscription starts after the first frame.

### Round 2

- **Fixed CL-1 (C-8):** each finish/consume call now has a 30 s timeout in the listener (`tipFinishTimeout`). On timeout the transaction is released and not thanked, so the store's redelivery is finished and thanked. The Play `restorePurchases` query has a 30 s timeout too (`restoreTimeout`).
- **Verification:** `dart format`: clean. `flutter analyze`: no issues. `flutter test`: 368 passed.
- **Residual risk:** if a timed-out finish later completes on the store side, that tip is finished but not thanked in this session.
