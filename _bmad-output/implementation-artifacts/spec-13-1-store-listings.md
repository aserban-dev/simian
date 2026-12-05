---
title: 'App Store and Google Play texts, icons, feature graphic and screenshot plan'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '203e91c1d0641a5a65cdad4453d691f46abd89ce'
review_loop_iteration: 0
followup_review_recommended: true
context:
  - '{project-root}/_bmad-output/implementation-artifacts/epic-13-context.md'
warnings: []
deferred:
  - summary: >-
      Notification icon ic_stat_simian is not referenced by the manifest or code yet.
    evidence: |-
      AndroidManifest.xml is outside this story's touches; the push-notification story must add the FCM default_notification_icon meta-data.
    location: >-
      mobile/android/app/src/main/res/drawable/ic_stat_simian.xml
    severity: medium
  - summary: >-
      store/tests is not run by the sdlc-commands tests gate or CI.
    evidence: |-
      AGENTS.md sdlc-commands block lists only orchestrator and web tests; changing it is an owner action.
    location: >-
      AGENTS.md
    severity: medium
  - summary: >-
      Placeholder host simian.example and support@simian.example pass the listing checks.
    evidence: |-
      Final host is set in story 12-2; a release guard should then reject .example values.
    location: >-
      store/listings/en.json
    severity: medium
  - summary: >-
      generate.py pixel decode/flatten is untested and committed PNGs are not checked against SVG sources.
    evidence: |-
      test_assets.py reads only PNG headers; a wrong unfilter would still pass.
    location: >-
      store/assets/generate.py
    severity: medium
  - summary: >-
      Safe-zone test uses literal shape points, not the drawable's pathData; adaptive icon has no themed (monochrome) layer.
    evidence: |-
      test_ac4_foreground_inside_safe_zone hard-codes points; monochrome layer removed in review because reusing the full-colour foreground renders as a blob.
    location: >-
      store/tests/test_assets.py
    severity: low
---

<intent-contract>

## Intent

**Problem:** Simian has no store listing texts and still ships Flutter's default launcher icons, so it cannot be submitted to the App Store or Google Play (FR-63, UX-DR18).

**Approach:** Add owner-ready listing texts (EN/ES, both stores) as JSON under `store/listings/`, brand icon and feature-graphic sources as SVG with a stdlib+`rsvg-convert` generator, the generated PNGs/vector drawables in the platform folders, a screenshot plan, and stdlib `unittest` checks for limits, wording and asset shape.

## Boundaries & Constraints

**Always:** Peek mark from `mobile/assets/brand/peek.svg` and DESIGN.md colours (banana `#F5C43A`, jungle `#1D6B50`, cream `#FFF8EE`); every listing text within the store limit; descriptions say purchases are pretend and tips are optional real payments; App Store text never names Google Play/Android and Play text never names App Store/Apple/iPhone; category Entertainment; privacy and deletion URLs point to `privacy.html` and `delete-account.html` on the placeholder host `https://simian.example/` (final host from story 12-2), support `support@simian.example`; tests use only the Python standard library and no network (T-3).

**Never:** the words demo/test/beta/trial (or Spanish prueba/demostración), "donation"/"donación", urgency wording, or third-party marketplace names (Amazon, eBay, AliExpress, Temu, Shein, Etsy, Walmart, Zalando, Alibaba, Mercado Libre) in any listing text; text inside raster artwork (fonts would not be deterministic); alpha in the iOS 1024 icon or the feature graphic; editing `AndroidManifest.xml`, `web/`, or the `sdlc-commands` block; real screenshots (features not built yet).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Limits | each field of `store/listings/{en,es}.json` | length ≤ limit (keywords ≤ 100 UTF-8 bytes) | test names field and length |
| Forbidden word | a text contains "Demo" or "prueba" | test fails naming the word | case-insensitive, whole word |
| Cross-store | App Store description says "Google Play" | test fails | — |
| Icon alpha | iOS 1024 PNG with colour type 6 | test fails | PNG header parsed with `struct` |

</intent-contract>

## Code Map

- `mobile/assets/brand/peek.svg`, `README.md` -- Peek source (viewBox 100); README gets the new asset list.
- `mobile/ios/Runner/Assets.xcassets/AppIcon.appiconset/Contents.json` -- filenames and sizes for the 15 PNGs to regenerate (keep names).
- `mobile/android/app/src/main/res/mipmap-*/ic_launcher.png` -- legacy icons 48/72/96/144/192 px; manifest already uses `@mipmap/ic_launcher` (read-only).
- `_bmad-output/planning-artifacts/ux-designs/ux-simian-2026-12-05/EXPERIENCE.md:197-210` -- draft texts, screenshot plan, asset descriptions.
- `store/privacy/README.md`, `store/privacy/tests/` -- layout and test style to mirror.
- `web/privacy.html`, `web/delete-account.html` -- page names the URLs point at.

## Tasks & Acceptance

**Execution:**
- `store/listings/en.json`, `store/listings/es.json` -- `app_store{name,subtitle,promotional_text,keywords,description}`, `google_play{title,short_description,full_description}`, `common{category,privacy_policy_url,account_deletion_url,support_email}`; descriptions as paragraph lists.
- `store/listings/screenshot-plan.md` -- 6 shots from EXPERIENCE.md with EN/ES captions and required device sizes per store.
- `store/assets/src/{icon,feature-graphic}.svg`, `store/assets/generate.py` -- sources and generator (rsvg-convert, then stdlib alpha strip); outputs iOS AppIcon PNGs, Android legacy mipmaps, `store/assets/ios-icon-1024.png`, `store/assets/play-icon-512.png`, `store/assets/feature-graphic-1024x500.png`.
- `mobile/android/app/src/main/res/mipmap-anydpi-v26/ic_launcher.xml`, `drawable/ic_launcher_foreground.xml`, `values/ic_launcher_background.xml`, `drawable/ic_stat_simian.xml` -- adaptive icon (Peek foreground in the 66 dp safe zone, banana background) and white monochrome notification icon (ears + basket).
- `store/tests/test_listings.py`, `store/tests/test_assets.py`, `store/README.md` -- checks and owner steps.

**Acceptance Criteria:**
- Given the listing files, when `python3 -m unittest discover -s store/tests -t store` runs, then every field of both locales is within its limit (AC-1).
- Given any listing text, when the test scans it, then no forbidden, urgency, donation, marketplace or other-store word appears and each description has the pretend and the real-tips statement (AC-2).
- Given `common`, when checked, then category is Entertainment, URLs are https and end in the two web page names, and support email is set (AC-3).
- Given the asset files, when checked, then the iOS 1024 icon is 1024×1024 without alpha, every AppIcon entry exists at its size, the adaptive icon XML names foreground and background, the notification drawable is single-colour white, and the feature graphic is 1024×500 without alpha (AC-4).

## Spec Change Log

## Review Triage Log

### 2026-12-06 — Review pass
- verdicts: 30 findings (blind 12, edge 11, verification-gap 4+2, intent 1 consolidated) — high 0, medium 9, low 10, false 3, maybe-false 8
- findings:
  - `[medium]` `[patch]` Monochrome layer reuses full-colour foreground, themed icon is a blob (blind, edge, vgap x2) — removed the `<monochrome>` layer and its README mention.
  - `[medium]` `[defer]` Notification icon unreferenced (blind, edge, vgap, intent) — manifest outside touches; push story wires it.
  - `[low]` `[reject]` EN/ES descriptions differ on play-card names — ES is a faithful summary; owner reviews Spanish copy.
  - `[medium]` `[patch]` "free"/"gratis" in App Store subtitle (guideline 2.3.7) — subtitles now "Shop for fun, track parcels" / "Compra jugando, sigue envíos".
  - `[low]` `[reject]` Keywords repeat name/subtitle words — cosmetic ASO tuning.
  - `[medium]` `[patch]` Curly apostrophe bypasses "don't miss" (blind, edge) — added "don’t miss" to the urgency list.
  - `[medium]` `[defer]` Placeholder host/email pass checks (blind, edge, intent) — host decided in story 12-2.
  - `[maybe-false]` `[reject]` Age/content rating answers missing — not in this story's ACs; story 13-2 covers audience.
  - `[medium]` `[defer]` No PNG-vs-SVG drift check; generator pixel logic untested (blind, vgap, intent).
  - `[low]` `[defer]` Safe-zone test uses literal points; pivot/scaleY ignored (blind, edge, vgap).
  - `[low]` `[reject]` test_ac3_bad_common_fields asserts only a count — direct but low value.
  - `[low]` `[reject]` generate.py robustness (no IHDR, filter>4, missing rsvg, missing filename key, duplicated size tables) (blind, edge x4) — dev-only script over trusted rsvg output.
  - `[medium]` `[defer]` store/tests not in gate or CI (blind, vgap, intent) — owner action.
  - `[maybe-false]` `[reject]` Missing description field raises KeyError (edge) — loud failure on malformed input is acceptable.
  - `[maybe-false]` `[reject]` Pipe in caption breaks table parse (edge) — no caption contains a pipe; count assertion fails loudly.
  - `[maybe-false]` `[reject]` Truncated PNG gives struct.error (edge) — loud failure is acceptable.
  - `[false]` `[reject]` Test lacks monochrome assertion (vgap) — layer removed.
  - `[false]` `[reject]` Character limits unverified against stores (intent) — limits are the published ones (30/30/170/100/4000; 30/80/4000).
  - `[false]` `[reject]` Copy differs from UX draft without reason (intent) — EXPERIENCE.md marks texts as drafts; change recorded below.

## Verification

**Commands:**
- `python3 -m unittest discover -s store/tests -t store -v` -- all pass
- `python3 -m unittest discover -s store/privacy/tests -t store/privacy` and `python3 -m unittest discover -s web/tests -t web` -- still pass

## Auto Run Result

Status: done

Summary: EN/ES listing texts for both stores (`store/listings/*.json`), screenshot plan, SVG sources and stdlib generator for icons and the Play feature graphic (`store/assets/`), regenerated iOS AppIcon and Android legacy mipmaps, Android adaptive icon (Peek on banana) and white notification icon, and 23 stdlib tests (`store/tests/`) covering AC-1..AC-4.

Patches applied: 3 medium (monochrome layer removed, subtitle wording, curly-apostrophe urgency). Deferred: 5 (see frontmatter). Rejected: listed in the triage log. Follow-up review recommended: true — two or more medium patches were applied; the risk is that the Android XML resources have never been through a Gradle/Flutter build.

Verification: `python3 -m unittest discover -s store/tests -t store` OK (23); `store/privacy/tests` OK; `web/tests` OK. No Android/iOS build was run.

Assumptions: subtitles avoid "Pay nothing"/"free" because tips are real payments; URLs use placeholder host `https://simian.example/` until story 12-2; notification icon is wired by the push story; tip sheet is not in screenshots (EXPERIENCE.md assumption).

