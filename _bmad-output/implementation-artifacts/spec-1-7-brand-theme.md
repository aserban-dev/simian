---
title: 'Story 1.7: One theme in core/ui from DESIGN.md tokens, bundled fonts and contrast test'
type: 'feature'
created: '2026-12-05'
status: 'in-review'
baseline_revision: 'f0eb1d1bf1e740f2a9f33bdaf21ac7baad83882f'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-1-context.md'
  - '{project-root}/_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/DESIGN.md'
  - '{project-root}/mobile/CLAUDE.md'
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** The app uses Flutter's default Material theme; every later screen (1.6 onward) needs the DESIGN.md look (colours light/dark, Fredoka/Nunito type, spacing, radii, elevation), the Peek logo, and adaptive Cupertino/Material widgets in one place.

**Approach:** Add `mobile/lib/core/ui/theme/` holding the DESIGN.md tokens as Dart constants (a `SimianPalette` `ThemeExtension` for light and dark, spacing, radii, elevation) and one `SimianTheme.light()/dark()` builder wired into `SimianApp` with `ThemeMode.system`. Bundle static Fredoka and Nunito TTFs with their OFL licence beside them, add the Peek logo (OD-1 default) to `assets/brand/` and as a widget, and add platform-picking widgets in `core/ui/adaptive`.

## Boundaries & Constraints

**Always:** Token values equal DESIGN.md exactly (a test parses DESIGN.md's `colors:` frontmatter and compares). Font sizes are not hard-coded: text roles take Material's default sizes so they scale with the OS text setting. Fonts are bundled assets, never fetched at runtime; each font folder holds `OFL.txt` and a `SOURCE.md` with origin URL and sha256. Contrast uses the WCAG 2.x formula, threshold 4.5:1. Adaptive widgets decide from `Theme.of(context).platform` (iOS/macOS → Cupertino).

**Never:** No `google_fonts` or other runtime font fetching; no new pub dependency (logo is drawn with `CustomPainter`; the SVG in `assets/brand/` is the source artwork); no in-app theme switch; no feature screens; no change to ARB strings beyond what a new widget's label needs.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Light OS setting | `platformBrightness: light` | `surface-base #FFF8EE` scaffold, `primary #1D6B50` | none |
| Dark OS setting | `platformBrightness: dark` | `#17130F` scaffold, `primary #74D3AF` | none |
| Contrast pair below AA | a pair < 4.5:1 | contrast test fails naming theme, pair, ratio | test failure |
| iOS platform | `TargetPlatform.iOS` | `CupertinoSwitch`, `CupertinoActivityIndicator`, `CupertinoTabBar` on compact | none |
| Android platform | `TargetPlatform.android` | Material `Switch`, `CircularProgressIndicator`, `NavigationBar` | none |
| 200% text | `textScaler 2.0` | text style sizes scale (no fixed size override) | none |

</intent-contract>

## Code Map

- `mobile/lib/app.dart` -- `SimianApp` `MaterialApp.router`; add `theme`, `darkTheme`, `themeMode: ThemeMode.system`.
- `mobile/lib/core/ui/adaptive/adaptive_shell.dart` -- bottom bar / rail shell (840 dp); story 1-2 deferred "only Material" (AD-11); compact bar becomes `CupertinoTabBar` on iOS.
- `mobile/test/app_test.dart` -- existing AC-4 shell tests run as Android (flutter_test default); must still pass.
- `mobile/test/core/l10n/hard_coded_strings_test.dart` -- fails on literals passed to `Text`/label params; new widgets must use `AppLocalizations`.
- `mobile/pubspec.yaml` -- add `fonts:` and `assets:` sections (outside `touches` but required to bundle).
- `_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/DESIGN.md` -- token source; `.working/contrast.py` lists the pairs UX checked.

## Tasks & Acceptance

**Execution:**
- `mobile/assets/fonts/{fredoka,nunito}/` -- static TTFs Fredoka 500/600, Nunito 400/700/800 instanced from the google/fonts OFL variable fonts; `OFL.txt` and `SOURCE.md` beside them -- AC-3.
- `mobile/assets/brand/peek.svg`, `README.md` -- Peek logo source artwork and OD-1 decision record -- AC-4.
- `mobile/lib/core/ui/theme/simian_palette.dart` -- token colours, light/dark, `textPairs` list, `ThemeExtension` -- AC-1, AC-2.
- `mobile/lib/core/ui/theme/simian_tokens.dart` -- spacing 4..48, radii sm/md/lg/full, card and play-card shadows -- AC-1.
- `mobile/lib/core/ui/theme/simian_theme.dart` -- `ThemeData` from palette and typography (display/title Fredoka, body/label/price/meta Nunito, price `tnum`) -- AC-1.
- `mobile/lib/core/ui/theme/contrast.dart` -- WCAG relative luminance and ratio -- AC-2.
- `mobile/lib/core/ui/brand/simian_logo.dart` -- `SimianLogo` painter with semantic label -- AC-4.
- `mobile/lib/core/ui/adaptive/` -- `usesCupertino`, `AdaptiveSwitch`, `AdaptiveProgressIndicator`; shell bar picks by platform -- AC-5.
- `mobile/lib/app.dart`, `mobile/pubspec.yaml`, `mobile/CLAUDE.md` -- wire theme, assets, document -- AC-1.
- `mobile/test/core/ui/` -- tests named with AC ids covering every matrix row -- T-1.

**Acceptance Criteria:**
- Given DESIGN.md, when the token test runs, then every `colors:` token equals the palette value, spacing and radii match, and the app's light/dark `ThemeData` use them with Fredoka/Nunito (AC-1).
- Given both palettes, when the contrast test runs, then every declared text/background pair is ≥ 4.5:1 and the pair list covers every `on-*`/text token (AC-2).
- Given `assets/fonts`, then each family folder has `OFL.txt` and `SOURCE.md`, every TTF in `pubspec.yaml` exists, and every TTF has a licence beside it (AC-3).
- Given `assets/brand`, then `peek.svg` and `README.md` (OD-1: Peek) exist and `SimianLogo` renders with a localised semantic label (AC-4).
- Given iOS vs Android platform, adaptive widgets render the Cupertino vs Material widget (AC-5).

## Spec Change Log

## Review Triage Log

## Design Notes

Flutter does not map `FontWeight` to a variable font's `wght` axis, so static instances per used weight are bundled (fonttools `varLib.instancer`, build-time). Fonts come from github.com/google/fonts (the publisher's repository) at build time, like a package download; the app contacts nothing. **Already done before implementation:** `mobile/assets/fonts/{fredoka,nunito}/` hold the five TTFs, `OFL.txt` and `SOURCE.md` (with hashes); do not re-download or regenerate them. Font family names to declare in `pubspec.yaml`: `Fredoka` (Medium 500, SemiBold 600) and `Nunito` (Regular 400, Bold 700, ExtraBold 800). The logo label needs one new ARB key (en + es) and `flutter gen-l10n`.

## Verification

**Commands:**
- `cd mobile && dart format --set-exit-if-changed .` -- expected: no changes
- `cd mobile && flutter analyze` -- expected: no issues
- `cd mobile && flutter test` -- expected: all pass
