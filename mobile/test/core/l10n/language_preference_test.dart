import 'dart:convert';
import 'dart:io';
import 'dart:ui';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/currency/currency.dart';
import 'package:simian/core/currency/currency_preference.dart';
import 'package:simian/core/l10n/language_preference.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/preferences_store.dart';

import '../../features/browse_fakes.dart';

Set<String> _keys(String path) =>
    (jsonDecode(File(path).readAsStringSync()) as Map<String, Object?>).keys
        .where((k) => !k.startsWith('@'))
        .toSet();

ProviderContainer _container(AppDatabase db, List<Locale> locales) {
  final c = ProviderContainer(
    overrides: [
      appDatabaseProvider.overrideWithValue(db),
      deviceLocalesProvider.overrideWithValue(locales),
    ],
  );
  addTearDown(c.dispose);
  return c;
}

void main() {
  test('AC-1 device es_ES is Spanish, fr_FR English', () {
    expect(resolveLanguage(const [Locale('es', 'ES')]), AppLanguage.es);
    expect(resolveLanguage(const [Locale('fr', 'FR')]), AppLanguage.en);
    expect(resolveLanguage(const []), AppLanguage.en);
    expect(resolveLanguage(const [Locale('fr'), Locale('es')]), AppLanguage.es);
  });

  test('AC-1 app_es.arb has every key of app_en.arb', () {
    expect(
      _keys('lib/core/l10n/app_es.arb'),
      _keys('lib/core/l10n/app_en.arb'),
    );
  });

  test('AC-2 default currency follows the device region', () {
    for (final (locale, currency) in [
      (const Locale('es', 'ES'), DisplayCurrency.eur),
      (const Locale('en', 'US'), DisplayCurrency.usd),
      (const Locale('en'), DisplayCurrency.usd),
      (const Locale('fr', 'FR'), DisplayCurrency.usd),
    ]) {
      final c = _container(memoryDatabase(), [locale]);
      addTearDown(c.read(appDatabaseProvider).close);
      expect(c.read(displayCurrencyProvider), currency, reason: '$locale');
    }
  });

  test(
    'AC-3 overrides persist across a new container on the same DB',
    () async {
      final db = memoryDatabase();
      addTearDown(db.close);
      final first = _container(db, const [Locale('en', 'ES')]);
      await first.read(languageOverrideProvider.future);
      await first.read(currencyOverrideProvider.future);
      await first.read(languageOverrideProvider.notifier).set(AppLanguage.es);
      await first
          .read(currencyOverrideProvider.notifier)
          .set(DisplayCurrency.gbp);
      expect(first.read(appLanguageProvider), AppLanguage.es);
      expect(first.read(displayCurrencyProvider), DisplayCurrency.gbp);

      final second = _container(db, const [Locale('en', 'ES')]);
      await second.read(languageOverrideProvider.future);
      await second.read(currencyOverrideProvider.future);
      expect(second.read(appLanguageProvider), AppLanguage.es);
      expect(second.read(displayCurrencyProvider), DisplayCurrency.gbp);

      await second.read(currencyOverrideProvider.notifier).set(null);
      expect(second.read(displayCurrencyProvider), DisplayCurrency.eur);
    },
  );

  test('AC-2 a corrupt stored value is no override', () async {
    final db = memoryDatabase();
    addTearDown(db.close);
    final store = PreferencesStore(db);
    await store.write(currencyPreferenceKey, 'XYZ');
    await store.write(languagePreferenceKey, 'fr');
    final c = _container(db, const [Locale('es', 'ES')]);
    expect(await c.read(currencyOverrideProvider.future), isNull);
    expect(await c.read(languageOverrideProvider.future), isNull);
    expect(c.read(displayCurrencyProvider), DisplayCurrency.eur);
  });

  test(
    'AC-3 a failed write is an error and the value is not applied',
    () async {
      final db = memoryDatabase();
      final c = _container(db, const [Locale('en', 'ES')]);
      await c.read(currencyOverrideProvider.future);
      await c.read(currencyOverrideProvider.notifier).set(DisplayCurrency.gbp);
      await db.close();
      await c.read(currencyOverrideProvider.notifier).set(DisplayCurrency.usd);
      expect(c.read(currencyOverrideProvider).hasError, isTrue);
      // The earlier choice stays in effect.
      expect(c.read(displayCurrencyProvider), DisplayCurrency.gbp);
    },
  );
}
