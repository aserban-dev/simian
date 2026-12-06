---
title: 'Photo credits, privacy policy link and About screens'
type: 'feature'
created: '2026-12-06'
status: 'in-review'
baseline_revision: 'd76da1c5a73b9d212735af3c136003e859414a54'
review_loop_iteration: 0
followup_review_recommended: false
context: ['{project-root}/mobile/CLAUDE.md']
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** The Profile tab is a placeholder, so nobody can see photo credits, open the privacy policy or read About (FR-52, FR-53, FR-17.AC-10).

**Approach:** Replace the Profile placeholder with a settings list (Photo credits, Privacy policy, About) that works for guests. Credits page through the public `GET /credits` via the generated client; privacy and source links open in the external browser; About shows name, version, pretend-purchases/real-tips copy, a "Support Simian" section and the support contact.

## Boundaries & Constraints

**Always:** all copy in `app_en.arb`/`app_es.arb` (C-M4) with semantic labels on every tappable row; load errors through `ErrorPanel` (AD-12); a null `creator_name` shows explicit "Unknown creator" copy (C-7); external links open with `LaunchMode.externalApplication` through one injectable launcher provider so tests never launch anything (T-3); version comes from an injectable provider; wording says "tip"/"support", never "donation".

**Never:** no account prompt on any of these screens; no API call except `GET /credits`; no hand edits to `packages/simian_api/` (C-M3); no new config key (privacy URL and support email are the same in every flavor, and the config test forbids repeated values); no tip purchase flow (story 10-5 wires the "Support Simian" action); no caching of credits in Drift.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Credits first page | `GET /credits` 200 with sources and items, `next_cursor` set | Sources (name + licence) and items (creator, link) listed; "Load more" shown | — |
| Next page | tap "Load more" | `GET /credits?cursor=<c>`; items appended; button hidden when `next_cursor` null | — |
| Unknown creator | item `creator_name: null` | "Unknown creator" copy | — |
| Load fails | transport error or 5xx | `ErrorPanel` with Retry; Retry refetches | mapped by `core/errors` |
| Tap source link | item row | launcher called with item `source_url`, external mode | launch returns false → snackbar "Couldn't open the link" |
| Privacy policy | tap row | launcher called with `https://simian.example/privacy.html` | same snackbar |

</intent-contract>

## Code Map

- `mobile/lib/core/router/app_router.dart` -- profile branch uses `PlaceholderTab`; replace with `ProfileScreen` route `/profile` plus children `credits`, `about` (like `_shopRoute`).
- `mobile/lib/core/api/simian_client.dart` -- `defaultApiProvider` (generated `DefaultApi`); `listCredits({String? cursor})` → `Response<CreditPage>`.
- `mobile/packages/simian_api/lib/src/model/credit_page.dart`, `credit_source.dart` (`source_`, `license`), `credit_item.dart` (`source_`, `license`, `creatorName?`, `sourceUrl`) -- read-only.
- `mobile/lib/core/ui/states/error_panel.dart` -- `ErrorPanel(error:, onRetry:, deviceOnline:)`; `skeleton.dart` `SkeletonBlock` for loading.
- `mobile/lib/core/l10n/app_en.arb`, `app_es.arb` -- add keys, then `flutter gen-l10n`.
- `store/listings/en.json:31-33` -- store-listed `privacy_policy_url` and `support_email` (placeholders until story 12-2).
- `mobile/test/features/browse_fakes.dart` -- `FakeApiAdapter`, `fakeOverrides`, `pumpBrowseApp(extra:)` for widget tests.
- `mobile/test/core/config/app_config_test.dart:122` -- forbids config values in `lib/`; unaffected since no new config key.

## Tasks & Acceptance

**Execution:**
- `mobile/pubspec.yaml` -- add `url_launcher` and `package_info_plus` (pinned by lock) -- external browser and app version.
- `mobile/lib/features/settings/domain/info_links.dart` -- `privacyPolicyUrl`, `supportEmail` constants (from store listing), `externalLinkLauncherProvider` (`Future<bool> Function(Uri)`, default url_launcher external mode), `appVersionProvider` (FutureProvider from `PackageInfo`).
- `mobile/lib/features/settings/data/credits_repository.dart` -- `CreditsRepository.page(cursor)` over `defaultApiProvider`.
- `mobile/lib/features/settings/ui/profile_screen.dart` -- list: Photo credits, Privacy policy, About.
- `mobile/lib/features/settings/ui/credits_screen.dart` -- paged credits per matrix.
- `mobile/lib/features/settings/ui/about_screen.dart` -- name, version, pretend/real copy, "Support Simian" section, support contact (tap → `mailto:`).
- `mobile/lib/core/router/app_router.dart` -- wire routes.
- `mobile/test/features/settings/info_screens_test.dart` -- widget tests named by AC id, covering the matrix.

**Acceptance Criteria:**
- AC-1: Given a guest (no session), when they open Profile → Photo credits, then sources with licences and creators with tappable source links are listed, paging with `next_cursor`.
- AC-2: Given Profile, when Privacy policy is tapped, then the store-listed URL is launched in external-application mode.
- AC-3: Given Profile → About, then it shows "Simian", the app version, that purchases are pretend and tips are real, "Support Simian" and the support contact.

## Spec Change Log

## Review Triage Log

## Verification

**Commands:**
- `dart format --output=none --set-exit-if-changed lib test tool` (from `mobile/`) -- no changes
- `flutter analyze` -- no issues
- `flutter test` -- all pass
