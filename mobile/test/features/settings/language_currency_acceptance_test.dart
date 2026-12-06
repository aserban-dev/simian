// QA acceptance tests for story 3-5 (language and currency preferences).
// Each test name carries the acceptance criterion it covers (T-1).
import 'dart:convert';
import 'dart:io';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/currency/currency.dart';
import 'package:simian/core/currency/currency_preference.dart';
import 'package:simian/core/l10n/language_preference.dart';
import 'package:simian/core/router/app_router.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/preferences_store.dart';

import '../browse_fakes.dart';

Map<String, Object?> _arb(String name) =>
    jsonDecode(File('lib/core/l10n/$name').readAsStringSync())
        as Map<String, Object?>;

Set<String> _placeholders(String text) =>
    RegExp(r'\{(\w+)').allMatches(text).map((m) => m.group(1)!).toSet();

void main() {
  testWidgets('AC-1 Spanish device with no override lists prices in EUR', (
    tester,
  ) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    await pumpBrowseApp(
      tester,
      db: db,
      locale: const Locale('es', 'ES'),
      extra: [
        deviceLocalesProvider.overrideWithValue(const [Locale('es', 'ES')]),
      ],
    );
    expect(find.text('Tienda'), findsWidgets);
    await tester.tap(find.text('Category 2'));
    await tester.pumpAndSettle();
    expect(find.text('19,99 €'), findsWidgets);
  });

  test('AC-1 app_es.arb is complete: no empty value, same placeholders', () {
    final en = _arb('app_en.arb');
    final es = _arb('app_es.arb');
    for (final key in en.keys.where((k) => !k.startsWith('@'))) {
      final value = es[key];
      expect(value, isA<String>(), reason: key);
      expect((value! as String).trim(), isNotEmpty, reason: key);
      expect(
        _placeholders(value as String),
        _placeholders(en[key]! as String),
        reason: key,
      );
    }
  });

  testWidgets('AC-3 Settings choices are stored in the catalogue scope and '
      'survive clearing the user scope', (tester) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    await pumpBrowseApp(tester, db: db);
    await tester.tap(find.text('Profile').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Currency'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Pound sterling (GBP)'));
    await tester.pumpAndSettle();

    expect(AppDatabase.tableScopes['config_entries'], StoreScope.catalogue);
    final store = PreferencesStore(db);
    expect(await store.read(currencyPreferenceKey), 'GBP');

    await db.clearScope(StoreScope.user);
    expect(await store.read(currencyPreferenceKey), 'GBP');
  });

  testWidgets('AC-3 picking a language relabels the shell at once and is '
      'stored', (tester) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    await pumpBrowseApp(tester, db: db);
    expect(find.text('Shop'), findsWidgets);
    await tester.tap(find.text('Profile').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Language'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Español'));
    await tester.pumpAndSettle();

    expect(find.text('Tienda'), findsWidgets);
    expect(find.text('Shop'), findsNothing);
    expect(await PreferencesStore(db).read(languagePreferenceKey), 'es');
  });

  testWidgets('AC-3 picking USD reprices the product detail at once', (
    tester,
  ) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    final c = await pumpBrowseApp(tester, db: db);
    c.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();
    expect(find.text('€19.99'), findsOneWidget);
    expect(find.text('€24.99'), findsOneWidget);

    await c.read(currencyOverrideProvider.future);
    await c.read(currencyOverrideProvider.notifier).set(DisplayCurrency.usd);
    await tester.pumpAndSettle();

    expect(find.textContaining('€'), findsNothing);
    expect(find.text('\$21.99'), findsOneWidget);
    expect(find.textContaining('\$'), findsNWidgets(2));
  });

  testWidgets('AC-3 a stored override applies on the next launch', (
    tester,
  ) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    await PreferencesStore(db).write(currencyPreferenceKey, 'USD');
    await PreferencesStore(db).write(languagePreferenceKey, 'es');
    await pumpBrowseApp(tester, db: db);
    expect(find.text('Tienda'), findsWidgets);
    await tester.tap(find.text('Category 2'));
    await tester.pumpAndSettle();
    expect(find.textContaining('21,99'), findsWidgets);
    expect(find.textContaining('€'), findsNothing);
  });
}
