---
title: 'Pure stage_at, position_at and delivery-window functions in core/delivery'
type: 'feature'
created: '2026-12-05'
status: 'done'
baseline_revision: 'f0eb1d1bf1e740f2a9f33bdaf21ac7baad83882f'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/mobile/CLAUDE.md'
  - '{project-root}/_bmad-output/implementation-artifacts/epic-6-context.md'
warnings: []
deferred:
  - summary: >-
      The mobile Dart tests (including the new delivery tests) are not run by the orchestrator tests gate or by CI.
    evidence: |-
      The sdlc-commands tests block in AGENTS.md lists only the orchestrator pytest and the web unittest; .github/workflows has no flutter test. Adding them is the existing owner TODO (owner PR).
    location: >-
      AGENTS.md sdlc-commands block
    severity: medium
  - summary: >-
      The device-time-zone test for formatDeliveryWindow cannot detect a missing toLocal() when the host time zone is UTC.
    evidence: |-
      Inputs are built from local wall-clock times; on a UTC host local == UTC dates. The suite was run manually under TZ=Pacific/Kiritimati and TZ=America/Los_Angeles and passed. A durable fix is to run flutter test under a pinned non-UTC TZ once the mobile test command is added to the gate (owner action), or to inject the zone conversion.
    location: >-
      mobile/test/core/delivery/delivery_window_test.dart
    severity: medium
---

<intent-contract>

## Intent

**Problem:** The app must show an order's stage, parcel position and delivery window computed on the device from four stored timestamps (AD-8, ADR 0033, C-6), so tracking works without the server. No such functions exist yet.

**Approach:** Add pure, time-zone-agnostic Dart functions in `mobile/lib/core/delivery/`: `stageAt(timestamps, now)`, `positionAt(origin, destination, shippedAt, deliveredAt, now)` (plus the clamped elapsed fraction it uses), and `formatDeliveryWindow(outForDeliveryAt, deliveredAt, locale)` which formats in the device time zone. Dart lowerCamelCase names stand for the spec's `stage_at` / `position_at`.

## Boundaries & Constraints

**Always:**
- Each boundary instant belongs to the later stage (now == `shipped_at` → shipped); "Delivered" at or after `delivered_at` (FR-26.AC-1).
- `now` is always a parameter; no `DateTime.now()` inside the module (T-5).
- Invalid timestamps (not `processing_at < shipped_at < out_for_delivery_at < delivered_at`) throw `ArgumentError`; never coerced (C-7).
- Position fraction is `(now − shipped_at) / (delivered_at − shipped_at)` clamped to [0, 1]; origin before shipping, destination at/after delivery (FR-27.AC-2).
- Window converts both instants with `toLocal()` before formatting with `intl` `DateFormat` for the given locale (FR-26.AC-4).
- Tests named with AC ids (T-1); files `snake_case.dart`.

**Never:** No UI widgets, stage labels/copy (story 6-2), timers, Riverpod providers, map code (6-3), network or storage. No edits outside `mobile/lib/core/delivery/` and `mobile/test/core/delivery/`. No new dependencies.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Before processing | now < processing_at | `orderPlaced` | — |
| Each boundary | now == processing_at / shipped_at / out_for_delivery_at / delivered_at | processing / shipped / outForDelivery / delivered | — |
| 1 µs before a boundary | now == boundary − 1µs | previous stage | — |
| Long after | now ≫ delivered_at | `delivered` | — |
| Bad order | shipped_at ≤ processing_at etc. | — | `ArgumentError` |
| Position before ship | now < shipped_at | origin | — |
| Position midway | now = midpoint | point halfway in lat and lng | — |
| Position after | now ≥ delivered_at | destination | — |
| Position bad range | deliveredAt ≤ shippedAt | — | `ArgumentError` |
| Window same month | Tue 8 Dec – Wed 9 Dec (local), `en` | `Tue 8 – Wed 9 Dec` | — |
| Window across months | Thu 31 Dec – Fri 1 Jan, `en` | `Thu 31 Dec – Fri 1 Jan` | — |
| Window same day | both on Tue 8 Dec | `Tue 8 Dec` | — |
| Window UTC input | UTC instants | formatted from their local-time dates | — |

</intent-contract>

## Code Map

- `mobile/lib/core/delivery/` -- new; does not exist yet. Pure Dart; may import `package:intl/intl.dart` only (intl ^0.20.2 already in `mobile/pubspec.yaml`).
- `mobile/test/core/delivery/` -- new; tests mirror existing style in `mobile/test/core/errors/app_error_code_test.dart` (`flutter_test`, AC ids in names).
- `mobile/test/core/l10n/hard_coded_strings_test.dart` -- read-only; scans `lib/` for string literals passed to `Text`/label params. Delivery code must not trip it (it passes no strings to widgets).
- `mobile/CLAUDE.md` -- read-only layout rules; `lib/core/<area>` is the place for shared pure code.
- `intl` locale data: tests call `initializeDateFormatting()` from `package:intl/date_symbol_data_local.dart` (in the app, `flutter_localizations` loads it).

## Tasks & Acceptance

**Execution:**
- `mobile/test/core/delivery/delivery_stage_test.dart` -- tests for every stage and every boundary (±1 µs), invalid order -- AC-1, written first (C-2).
- `mobile/test/core/delivery/parcel_position_test.dart` -- tests for origin before ship, at ship, midpoint, quarter, at/after delivery, invalid range -- AC-2.
- `mobile/test/core/delivery/delivery_window_test.dart` -- tests per window rows above for `en` and one `es` case, inputs built from local `DateTime(...)` then `.toUtc()` so results are TZ-independent -- AC-3.
- `mobile/lib/core/delivery/delivery_stage.dart` -- `enum DeliveryStage`, `class DeliveryTimestamps` (validating constructor), `DeliveryStage stageAt(DeliveryTimestamps, DateTime now)`.
- `mobile/lib/core/delivery/parcel_position.dart` -- `class GeoPoint(latitude, longitude)` with value equality, `double elapsedFraction(shippedAt, deliveredAt, now)`, `GeoPoint positionAt(origin, destination, shippedAt, deliveredAt, now)`.
- `mobile/lib/core/delivery/delivery_window.dart` -- `String formatDeliveryWindow(DateTime outForDeliveryAt, DateTime deliveredAt, String locale)`.

**Acceptance Criteria:**
- Given an order's four timestamps, when `stageAt` is called at, just before and after each boundary, then it returns the FR-26.AC-1 stage with boundary instants in the later stage (AC-1).
- Given origin, destination, `shippedAt`, `deliveredAt`, when `positionAt` is called at any `now`, then the point is the straight-line interpolation by the clamped [0, 1] elapsed fraction, origin before shipping (AC-2).
- Given UTC `outForDeliveryAt`/`deliveredAt`, when `formatDeliveryWindow` is called, then the dates shown are those of the device time zone, e.g. `Tue 8 – Wed 9 Dec` (AC-3).

## Spec Change Log

## Review Triage Log

### 2026-12-05 — Review pass
- verdicts: 24 findings — high 0, medium 4, low 13, false 7, maybe-false 0
- findings:
  - `[low]` `[reject]` Blind: fixed `EEE d MMM` patterns are not month-first for en_US/de — the app ships only `en` and `es` (ARB), and the pattern yields the required example `Tue 8 – Wed 9 Dec`; skeletons would produce `Tue, Dec 8`, contradicting it.
  - `[low]` `[reject]` Blind: window accepts `deliveredAt == outForDeliveryAt` while `DeliveryTimestamps` rejects it — harmless superset; valid orders never hit it; adding the check is a new branch for no user effect.
  - `[false]` `[reject]` Blind: `positionAt`/`formatDeliveryWindow` take raw `DateTime`s — AD-8 specifies `position_at(origin, destination, shipped_at, delivered_at, now)` with raw arguments.
  - `[medium]` `[defer]` Blind: time-zone tests prove nothing on a UTC host — true for the window test (stage/fraction compare instants, so unaffected); fix needs a pinned TZ in the gate command (owner) or injected zone; deferred.
  - `[low]` `[reject]` Blind: `GeoPoint` does not validate NaN/range — coordinates come from the server's fixed warehouse list and the user address; adding guards is new complexity for an unlikely case.
  - `[low]` `[reject]` Blind: antimeridian interpolation goes the long way — warehouses and addresses are in Spain; never met in practice.
  - `[false]` `[reject]` Blind: cross-year window is ambiguous without the year — windows span ≤ 5 days, so `Thu 31 Dec – Fri 1 Jan` is unambiguous; `Mon 8 Dec – Wed 8 Dec` across years cannot occur.
  - `[low]` `[reject]` Blind: missing error-path tests (out-of-order variants, param names, DST, unknown locale) — each constructor check already has a failing-order test; extra variants add little.
  - `[low]` `[reject]` Blind: `DeliveryTimestamps` lacks `==`/`hashCode` — no consumer yet (6-2 may add it); adds public surface.
  - `[low]` `[reject]` Blind: test names use story AC ids not FR ids — T-1 asks for the story's AC ids; doc comments cite the FR ids.
  - `[low]` `[reject]` Edge: antimeridian — duplicate of the Blind finding; same reason.
  - `[low]` `[reject]` Edge: `GeoPoint` invalid coordinates — duplicate; same reason.
  - `[low]` `[reject]` Edge: unknown/uninitialised locale throws — callers pass the app's supported locale, whose data `flutter_localizations` loads; documented in the doc comment.
  - `[low]` `[reject]` Edge: locale-specific field order — duplicate of the first Blind finding.
  - `[false]` `[reject]` Edge: year dropped across year boundary — duplicate; ≤ 5-day window is unambiguous.
  - `[medium]` `[defer]` Verification gap: new Dart tests not run by the tests gate or CI — pre-existing owner TODO in AGENTS.md; this story cannot edit the gate.
  - `[medium]` `[defer]` Verification gap: window TZ test is blind on UTC hosts — grouped with the Blind TZ finding; deferred.
  - `[false]` `[reject]` Intent: expectations live at the UI surface, tests at function surface — story 6.1's ACs and `touches` are the pure functions; UI is 6-2/6-3.
  - `[low]` `[reject]` Intent: `stageAt`/`positionAt` instead of `stage_at`/`position_at` — Dart lint `non_constant_identifier_names` requires lowerCamelCase; recorded as an assumption.
  - `[low]` `[reject]` Intent: window returns a string with a `locale` parameter, hard-coded separator, single-day collapse — AC-3 says "formats"; locale is needed for `es`; collapse avoids `Tue 8 – Tue 8 Dec`.
  - `[medium]` `[defer]` Intent: implicit device time zone via `toLocal()` — same root cause as the TZ test finding; deferred with it.
  - `[false]` `[reject]` Intent: strict validation throws on a bad server payload — C-7 requires rejecting invalid input, never coercing.
  - `[false]` `[reject]` Intent: extra public `elapsedFraction`/`GeoPoint` — `GeoPoint` is the origin/destination type AD-8's signature needs; the fraction is the AC-2 quantity itself.
  - `[false]` `[reject]` Intent: tests not in the gate — duplicate of the verification-gap finding (counted there as deferred); no separate defect.

## Design Notes

Window patterns: same day → `EEE d MMM`; same month and year → `EEE d` + ` – ` + `EEE d MMM`; otherwise `EEE d MMM` – `EEE d MMM`. The en dash with spaces is a locale-neutral range separator, not translatable copy (C-M4 covers words). Year is omitted: the window spans ≤ 5 days.

## Verification

**Commands:**
- `cd mobile && dart format --set-exit-if-changed .` -- expected: no changes
- `cd mobile && flutter analyze` -- expected: No issues found
- `cd mobile && flutter test` -- expected: all pass

## Auto Run Result

Status: done

**Summary:** Added pure, clock-free delivery functions in `mobile/lib/core/delivery/` (AD-8, ADR 0033, C-6): `stageAt` over validated `DeliveryTimestamps` (boundary instants belong to the later stage), `elapsedFraction`/`positionAt` (straight line, clamped to [0, 1], origin before shipping), and `formatDeliveryWindow` (device time zone, intl, e.g. `Tue 8 – Wed 9 Dec`). 27 tests named with AC ids (T-1).

**Files:**
- `mobile/lib/core/delivery/delivery_stage.dart` -- `DeliveryStage`, `DeliveryTimestamps` (rejects non-increasing timestamps, C-7), `stageAt`.
- `mobile/lib/core/delivery/parcel_position.dart` -- `GeoPoint`, `elapsedFraction`, `positionAt`.
- `mobile/lib/core/delivery/delivery_window.dart` -- `formatDeliveryWindow`.
- `mobile/test/core/delivery/delivery_stage_test.dart` -- AC-1 boundaries (exact, ±1 µs), invalid order.
- `mobile/test/core/delivery/parcel_position_test.dart` -- AC-2 interpolation, clamping, invalid range.
- `mobile/test/core/delivery/delivery_window_test.dart` -- AC-3 same month, across months/years, same day, near-midnight UTC input, `es`.

**Review:** 24 findings; 0 patches; 4 deferred (2 root causes: mobile tests not in the gate/CI — owner TODO; window TZ test blind on UTC hosts); 20 rejected with reasons in the triage log.

**Follow-up review recommended:** false (no patches; high 0, medium 0, low 0 patched).

**Verification:** from `mobile/`: `dart format --set-exit-if-changed .` no changes; `flutter analyze` no issues; `flutter test` all tests passed (full suite, incl. hard-coded-strings check). Delivery tests also pass under `TZ=Pacific/Kiritimati` and `TZ=America/Los_Angeles` (implementer run).

**Residual risks:** the `tests` gate does not run `flutter test` until the owner adds it; window formatting uses fixed `EEE d MMM` patterns suited to `en`/`es` only.
