---
title: 'Device-locale defaults, guest overrides and live repricing'
type: 'feature'
created: '2026-12-06'
status: 'done'
baseline_revision: '3eccf12f27c70208de193e44e5719a14a286a626'
review_loop_iteration: 0
followup_review_recommended: false
context:
  - '{project-root}/mobile/CLAUDE.md'
warnings: []
deferred: []
---

<intent-contract>

## Intent

**Problem:** The app always shows prices in EUR and only follows the device language implicitly; a guest cannot choose a language or currency, and nothing reprices when they do (FR-29, FR-30).

**Approach:** Device-derived defaults (language: device if `en`/`es`, else `en`; currency: region ES → EUR, US → USD, else USD), guest overrides persisted in the `catalogue`-scope `config_entries` table, exposed as Riverpod providers that `SimianApp` and every price widget watch, and a Settings screen on the Profile tab with native list pickers.

## Boundaries & Constraints

**Always:** Money stays `int` EUR minor until display; only `lib/core/currency` converts and formats it (C-6). Every string in ARB, en and es complete (C-M4, FR-29.AC-5). Overrides survive restart and apply without restart. Tests are deterministic (injected device locale/region, in-memory Drift).

**Never:** No `PATCH /me` or signed-in carry-over (story 4-8). No new Drift table or schema bump. No new external system or package. No basket subtotal (no basket yet).

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Supported device language | device `es_ES`, no override | Spanish UI, EUR | none |
| Unsupported language | device `fr_FR`, no override | English UI; currency USD (FR unmapped) | none |
| US region | device `en_US` | USD prices (`$21.99` for 1999 EUR-minor) | none |
| No region | device `en` | USD | none |
| Override set | guest picks Español / GBP | UI and every visible price switch at once; persisted | store write failure surfaces as error of the provider, value not applied |
| Corrupt stored value | `pref.currency = "XYZ"` | treated as no override (device default) | none (C-7: null, not coerced) |

</intent-contract>

## Code Map

- `mobile/lib/core/currency/currency.dart` -- `DisplayCurrency`, `CurrencyService`, `FixedRateSource` (story 3-3); reuse, add no rate maths elsewhere.
- `mobile/lib/features/catalogue/domain/money.dart` -- `formatEurMinor` (EUR only); replace with a core formatter and delete it.
- `mobile/lib/features/catalogue/ui/price_rating.dart` -- `PriceView` + static `semanticsLabel`; `product_card.dart:32` builds the card label from it.
- `mobile/lib/features/product/ui/product_detail_screen.dart:88-105` -- duplicate EUR price row.
- `mobile/lib/core/store/app_database.dart` -- `ConfigEntries` (catalogue scope, key/value), `appDatabaseProvider`.
- `mobile/lib/app.dart` -- `MaterialApp.router`; add `locale` and resolution callback.
- `mobile/lib/main.dart` -- preload overrides before `runApp` (tip listener order test must keep passing).
- `mobile/lib/core/router/app_router.dart` -- Profile tab is `PlaceholderTab`; route it to settings.
- `mobile/test/features/browse_fakes.dart` -- in-memory DB / fake overrides for widget tests.
- `mobile/test/core/l10n/hard_coded_strings_test.dart` -- forbids literal UI strings.

## Tasks & Acceptance

**Execution:**
- `mobile/lib/core/store/preferences_store.dart` -- `PreferencesStore` read/write/delete of `config_entries` keys -- only repositories/core store write Drift (C-M2).
- `mobile/lib/core/l10n/language_preference.dart` -- `AppLanguage`, `resolveLanguage`, `languageOverrideProvider` (AsyncNotifier, key `pref.language`).
- `mobile/lib/core/currency/currency_preference.dart` -- `currencyForRegion`, `deviceRegionProvider`, `currencyOverrideProvider` (key `pref.currency`), `displayCurrencyProvider`, `currencyServiceProvider`.
- `mobile/lib/core/currency/money_format.dart` -- `formatPrice(eurMinor, currency, service, locale)` with `NumberFormat.simpleCurrency`.
- `mobile/lib/app.dart`, `mobile/lib/main.dart` -- watch language override; preload both overrides.
- `price_rating.dart`, `product_card.dart`, `product_detail_screen.dart`, `money.dart` -- use display currency (Consumer widgets) so a change reprices at once.
- `mobile/lib/features/settings/ui/settings_screen.dart` + router -- Settings (Language, Currency) and two picker pages.
- `mobile/lib/core/l10n/app_en.arb`, `app_es.arb` -- new keys, regenerated `AppLocalizations`.
- Tests under `mobile/test/core/l10n/`, `mobile/test/core/currency/`, `mobile/test/features/settings/`.

**Acceptance Criteria:**
- Given device locale `es_ES` and no override, when the app launches, then UI is Spanish and prices EUR; given `fr_FR`, then English (AC-1).
- Given every key in `app_en.arb`, then `app_es.arb` has the same keys (AC-1, FR-29.AC-5).
- Given region ES/US/other, then the default currency is EUR/USD/USD (AC-2).
- Given a listing on screen, when the guest picks USD in Settings, then visible prices change without restart, and after re-creating the provider container on the same DB the override is still applied (AC-3).

## Spec Change Log

## Review Triage Log

## Design Notes

Store writes go through `core/store` rather than `features/settings/data` because both `app.dart` and the catalogue/product price widgets need the providers, and a feature may not import another feature's `data` (C-M2). Language override `null` → `MaterialApp.locale = null` so Flutter's resolution follows the device; the `localeListResolutionCallback` picks the first supported device language, else `en`.

## Verification

**Commands:**
- `cd mobile && dart format --output=none --set-exit-if-changed lib test tool` -- expected: no changes
- `cd mobile && flutter analyze` -- expected: no issues
- `cd mobile && flutter test` -- expected: all pass

## Auto Run Result

Status: done
Round 2 re-applied the round-1 work, which was lost when that round timed out, and verified it: `dart format` reports no changes, `flutter analyze` finds no issues, and `flutter test` passes 403 tests.

Review triage (Filofteia (Code Reviewer), verdict pass):
- C-6 double division in `formatPrice`: kept. It happens only at display and is exact for any realistic price.
- Rates come from story 3-3's `FixedRateSource`, not `GET /currencies`: recorded as an assumption. A follow-up story should feed rates from the API.
- `mobile/CLAUDE.md` still mentions `formatEurMinor` and EUR-only prices: this is bookkeeping for the learn step (D-1).
