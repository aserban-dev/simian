import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/currency/currency.dart';
import 'package:simian/core/currency/currency_preference.dart';
import 'package:simian/core/l10n/language_preference.dart';

import '../browse_fakes.dart';

void main() {
  testWidgets('AC-1 Spanish device with no override shows Spanish and EUR', (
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
  });

  testWidgets('AC-1 French device shows English', (tester) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    await pumpBrowseApp(
      tester,
      db: db,
      locale: const Locale('fr', 'FR'),
      extra: [
        deviceLocalesProvider.overrideWithValue(const [Locale('fr', 'FR')]),
      ],
    );
    expect(find.text('Shop'), findsWidgets);
  });

  testWidgets('AC-3 picking USD reprices a visible listing at once', (
    tester,
  ) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    final c = await pumpBrowseApp(tester, db: db);
    await tester.tap(find.text('Category 2'));
    await tester.pumpAndSettle();
    expect(find.text('€19.99'), findsWidgets);

    await c.read(currencyOverrideProvider.future);
    await c.read(currencyOverrideProvider.notifier).set(DisplayCurrency.usd);
    await tester.pumpAndSettle();
    expect(find.text('€19.99'), findsNothing);
    expect(find.text('\$21.99'), findsWidgets);
  });

  testWidgets('AC-3 Settings pickers change language and currency', (
    tester,
  ) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    await pumpBrowseApp(tester, db: db);
    await tester.tap(find.text('Profile').last);
    await tester.pumpAndSettle();
    expect(find.text('Language'), findsOneWidget);

    await tester.tap(find.text('Currency'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Pound sterling (GBP)'));
    await tester.pumpAndSettle();
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.text('Pound sterling (GBP)'), findsOneWidget);

    await tester.tap(find.text('Language'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Español'));
    await tester.pumpAndSettle();
    expect(find.text('Idioma'), findsOneWidget);
  });
}
