---
title: 'Story 3.7: core/errors mapper, inline error panels, mascot empty states and skeletons'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '33bca05a65c5efeb950a61e662ed50ce7ed359b4'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/mobile/CLAUDE.md']
warnings: ['oversized']
deferred: []
---

<intent-contract>

## Intent

**Problem:** Screens show one generic `loadErrorMessage` for every failure, there is no shared empty-state or skeleton widget, and no mascot art exists, so FR-42 (distinct inline error copy with a way forward) and FR-43 (seven mascot empty states) are unmet.

**Approach:** One mapper in `lib/core/errors/` turns any thrown error (Dio problem+json `code`, transport failure) into an `AppErrorCode` and each code into ARB copy; `lib/core/ui/states/` gets an inline `ErrorPanel`, an `EmptyState` for the seven kinds with a painted `Mascot`, and a `SkeletonBlock` whose shimmer stops under Reduce Motion. Existing screens switch from `LoadErrorView` to `ErrorPanel`, and `ProductCardSkeleton` uses `SkeletonBlock`.

## Boundaries & Constraints

**Always:** every string in `app_en.arb` and `app_es.arb` (C-M4); every button and the mascot carry semantic labels; no screen maps errors itself (AD-12); copy follows "what happened + next step"; no raw server text, status code or stack trace reaches the UI; mascot art is original, sources in `mobile/assets/mascot/*.svg`, drawn in-app by a `CustomPainter` (no SVG package, like `PeekPainter`); tests named with AC ids (T-1), deterministic (T-5).

**Never:** modal dialogs for errors; new pub dependencies; connectivity detection (story 3-6); wiring the empty states into basket/orders/wishlist/search/addresses screens (those screens arrive in stories 3-4, 4-5 and later); account-prompt navigation (story 4-5); editing the generated client.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Problem code | `DioException.badResponse` with body `{"code":"rate_limited",…}` (Map or JSON string) | `AppErrorCode.rateLimited`, rate-limited copy | — |
| Unknown code | body code `teapot`, no body, non-JSON body, non-Dio error | `AppErrorCode.unknown`, generic retry copy | never throws |
| No internet | `DioExceptionType.connectionError` | `offline` | if caller passes `deviceOnline: true` → `unreachable` |
| Backend unreachable | connection/send/receive timeout | `unreachable` | if `deviceOnline: false` → `offline` |
| Backend error | 5xx problem `internal` / `unavailable` | backend-error copy | — |
| Store purchase failed | `AppErrorCode.storePurchaseFailed` (client code, no wire value) | purchase-failed copy | — |
| Retry unlikely | `notFound` in `ErrorPanel` under a `GoRouter` | "Retry" plus secondary "Go to Home" (`/shop`) | — |

</intent-contract>

## Code Map

- `mobile/lib/core/errors/app_error_code.dart` -- existing enum with `problemCode` and `fromProblemCode`; add `storePurchaseFailed(null)`. Test `test/core/errors/app_error_code_test.dart` stays valid.
- `mobile/lib/core/ui/load_error_view.dart` -- generic panel used by `home_screen.dart:26`, `subcategory_screen.dart:29`, `listing_screen.dart:71` (catalogue) and `product_detail_screen.dart:30`; replaced by `ErrorPanel` and deleted (no dead code, C-10).
- `mobile/lib/features/catalogue/ui/product_card.dart:82` -- `ProductCardSkeleton` with static `surfaceSunken` boxes; swap boxes for `SkeletonBlock`.
- `mobile/lib/features/catalogue/domain/listing_controller.dart:25` -- `ListingState.error` holds the thrown object; pass it to `ErrorPanel`.
- `mobile/lib/core/ui/brand/simian_logo.dart` -- `PeekPainter` pattern (viewBox 100, fixed artwork colours) to copy for `MascotPainter`.
- `mobile/lib/core/ui/theme/` -- `context.palette` (`surfaceSunken`, `danger`, `inkSecondary`), `SimianSpacing`, `SimianRadii`.
- `mobile/lib/core/l10n/app_en.arb` / `app_es.arb` -- template + Spanish; regenerate with `flutter gen-l10n`. Keep key `retry` ("Retry"): existing browse tests tap it.
- `mobile/test/core/l10n/hard_coded_strings_test.dart` -- fails on literals passed to `Text`/`label:` etc.
- `mobile/test/features/catalogue/browse_test.dart:134` -- failing page throws `DioException.connectionError` and expects "Retry"; keep green.

## Tasks & Acceptance

**Execution:**
- `mobile/lib/core/errors/app_error_code.dart` -- add `storePurchaseFailed` -- FR-42.AC-1 fourth case.
- `mobile/lib/core/errors/error_mapper.dart` -- `AppErrorCode appErrorCodeOf(Object error, {bool? deviceOnline})` per matrix; `String errorMessage(AppLocalizations, AppErrorCode)` exhaustive switch; `bool retryLikelyHelps(AppErrorCode)` (false for `notFound`, `validationFailed`, `geocodeNoMatch`, `unauthenticated`, `integrityRequired`) -- AC-1.
- `mobile/lib/core/l10n/app_en.arb`, `app_es.arb` + regenerated `app_localizations*.dart` -- one `error*` key per code (offline, unreachable, backend error shared by `internal`/`unavailable`, purchase failed, generic, and each remaining AD-12 code), `goHome`, `errorIconLabel`, seven `empty*Message` + action labels, mascot labels; remove `loadErrorMessage`.
- `mobile/lib/core/ui/states/error_panel.dart` -- `ErrorPanel({required Object error, required VoidCallback onRetry, bool? deviceOnline})`: error icon, mapped message, `FilledButton` Retry, secondary `TextButton` "Go to Home" when `!retryLikelyHelps` and a `GoRouter` is in scope; a `liveRegion` semantics node so it is announced -- AC-2.
- `mobile/lib/core/ui/states/mascot.dart` + `mobile/assets/mascot/{basket,parcel,binoculars,map-pin}.svg` + `README.md` -- `MascotPose` enum, `MascotPainter` drawing each pose's SVG shapes; `Mascot` sizes to `min(160, 160 / textScale)` but not under 96 -- AC-3.
- `mobile/lib/core/ui/states/empty_state.dart` -- `EmptyStateKind` (7 values) → pose, message, action label; `EmptyState({kind, onAction})` with mascot, `titleLarge` line, one `FilledButton`; mascot + message merged into one semantics group -- AC-3.
- `mobile/lib/core/ui/states/skeleton.dart` -- `SkeletonBlock({height, width, radius})`: `surfaceSunken` box with an animated shimmer; static box when `MediaQuery.disableAnimationsOf` is true; excluded from semantics -- AC-3.
- Four screens + `product_card.dart` -- use `ErrorPanel(error: e, …)` and `SkeletonBlock`; delete `load_error_view.dart` -- FR-42.AC-3 inline on real screens.
- `mobile/test/core/errors/error_mapper_test.dart`, `test/core/ui/states/*_test.dart`, `test/core/ui/assets_test.dart` -- matrix rows, distinct copy for the four FR-42 cases in en and es, panel actions, seven empty states, reduce-motion skeleton, mascot SVG files exist.

**Acceptance Criteria:**
- Given any AD-12 code, `offline`, `unreachable` or an unknown code, when mapped, then a non-empty localised message is returned and unknown maps to the generic retry message (AC-1).
- Given the four FR-42 cases, when rendered in `ErrorPanel` in en and es, then four distinct messages appear inline with a Retry button (plus Go to Home for not-found) and no dialog (AC-2).
- Given a catalogue screen whose load fails offline, when shown, then the no-internet copy and Retry appear inline (AC-2).
- Given each of the seven `EmptyStateKind`s, when rendered, then a mascot, its message and its action button show and tapping calls `onAction` (AC-3).
- Given Reduce Motion on, when a `SkeletonBlock` renders, then no animation ticks (`pumpAndSettle` completes); with it off the shimmer animates (AC-3).

## Spec Change Log

- Round 2: I/O matrix gains "5xx without a known problem code → `unavailable` (backend-error copy)" (CR-2).
- Round 4: rebased onto `origin/main` (stories 2-1, 3-6, 3-8), which the `ci_green` rebase step could not do (conflicts). 3-6's `LoadErrorView` and its `loadErrorMessage`/`offlineNeedsConnection` strings are replaced by `ErrorPanel` and the 3-7 copy; 3-6 tests now expect the 3-7 offline/backend copy. `isTransportFailure` moved to `core/errors/transport_failure.dart` (re-exported by `core/connectivity`) so no file outside `core/errors` classifies errors (AC-1). `ErrorPanel` does not read `connectivityProvider`: 3-6 marks a timeout offline, while 3-7 shows a timeout as unreachable.

## Review Triage Log

Round 2 (stage 7 review of r1, 99ee3f9):
- Gate blocker `code_review-outcome` (AD-16): the reviewer's own probe file `mobile/test/zz_tmp_review_probe_test.dart` was never committed and is not in the tree; nothing to change in code.
- CR-1 (major, fixed): `SkeletonBlock` with a null width now fills the parent's maximum width (`width ?? double.infinity`), so the first `ProductCardSkeleton` title bar is visible; test `a null width fills a loose parent width`.
- CR-2 (major, fixed): a 5xx response without a known problem code (for example an HTML 502) maps to `AppErrorCode.unavailable` (backend-error copy); a known code still wins. Matrix test added.
- CR-3 (minor, fixed): `SkeletonBlock` decides Reduce Motion once, in `didChangeDependencies` (`_still`).
- CL-2 (minor, fixed): the error icon size is `ErrorPanel.iconSize`.
- CL-1 (minor, deferred): spinners on home, subcategory and product detail screens are outside this story's scope; a later story converts them to skeletons.

## Design Notes

Offline vs unreachable without a connectivity service: a `connectionError` (DNS/socket failure) is most often no network, a timeout is most often a slow or down backend. `deviceOnline` lets story 3-6 override this once it knows connectivity. Empty-state poses: guest basket, empty basket, empty wishlist → basket; guest orders, no orders → parcel; search → binoculars; addresses → map pin (the design gives no wishlist/no-orders pose).

## Verification

**Commands:**
- `cd mobile && flutter gen-l10n` -- regenerates localisations without errors
- `cd mobile && dart format --output=none --set-exit-if-changed lib test` -- exit 0
- `cd mobile && flutter analyze` -- no issues
- `cd mobile && flutter test` -- all pass

## Auto Run Result

Status: done (round 2: review findings CR-1, CR-2, CR-3, CL-2 fixed; `flutter analyze` no issues, `flutter test` 219 passed)

Round 4: round 3's dev step timed out; the real blocker was the failed rebase in `ci_green` (r3). Branch rebased onto `origin/main` 8079d98 with conflicts resolved as in the Spec Change Log; `dart format` clean, `flutter analyze` no issues, `flutter test` 294 passed.

Round 1: in-review
Implemented and verified: `dart format` clean, `flutter analyze` no issues, `flutter test` all passed (205 tests), I/O matrix rows covered by `test/core/errors/error_mapper_test.dart` and `test/core/ui/states/error_panel_test.dart`.
The build-auto review step (step-04) did not run because the run's USD budget was nearly used up; the stage 7 reviews (Filofteia (Code Reviewer), Veronel (Security & Compliance)) cover it.
