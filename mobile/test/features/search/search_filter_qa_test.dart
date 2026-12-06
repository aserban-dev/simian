// QA acceptance tests for story 3-4 (search screen, filter and sort sheet,
// active-filter chips). Test names carry the criterion IDs (T-1); the API is
// a fake adapter and the clock is fixed (T-3, T-5).
import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/currency/currency.dart';
import 'package:simian/core/currency/currency_preference.dart';
import 'package:simian/core/store/cache_then_network.dart';
import 'package:simian/features/search/data/recent_searches_repository.dart';
import 'package:simian/features/search/ui/search_screen.dart';

import '../browse_fakes.dart';

List<RequestOptions> _products(FakeApiAdapter a) =>
    a.requests.where((r) => r.path == '/products').toList();

Future<void> _openSearch(WidgetTester tester) async {
  await tester.tap(find.byType(TextField));
  await tester.pumpAndSettle();
}

Future<void> _openResults(WidgetTester tester, String q) async {
  await _openSearch(tester);
  await tester.enterText(find.byType(TextField), q);
  await tester.testTextInput.receiveAction(TextInputAction.search);
  await tester.pumpAndSettle();
}

Future<void> _openSheet(WidgetTester tester) async {
  await tester.tap(find.textContaining('Filter'));
  await tester.pumpAndSettle();
}

Future<void> _applySheet(WidgetTester tester) async {
  await tester.tap(find.byType(FilledButton));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('AC-1 Home search field opens search with stored recents', (
    tester,
  ) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    final repo = RecentSearchesRepository(CacheStore(db), () => fixedNow);
    await tester.runAsync(() async {
      await repo.add('chair');
      await repo.add('lamp');
    });

    await pumpBrowseApp(tester, db: db);
    await _openSearch(tester);

    expect(find.text('Recent searches'), findsOneWidget);
    final lamp = tester.getTopLeft(find.text('lamp')).dy;
    final chair = tester.getTopLeft(find.text('chair')).dy;
    expect(lamp, lessThan(chair), reason: 'newest first');
    expect(find.bySemanticsLabel('Search again for lamp'), findsOneWidget);
  });

  testWidgets('AC-1 tapping a recent query opens its results', (tester) async {
    final db = memoryDatabase();
    addTearDown(db.close);
    await tester.runAsync(
      () =>
          RecentSearchesRepository(CacheStore(db), () => fixedNow).add('lamp'),
    );
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, db: db);
    await _openSearch(tester);

    await tester.tap(find.text('lamp'));
    await tester.pumpAndSettle();

    expect(_products(adapter).last.queryParameters['q'], 'lamp');
    expect(find.text('Product p1'), findsOneWidget);
  });

  testWidgets('AC-1 clearing recents empties the on-device list', (
    tester,
  ) async {
    final container = await pumpBrowseApp(tester);
    await _openResults(tester, 'lamp');
    await tester.pageBack();
    await tester.pumpAndSettle();
    expect(find.widgetWithText(ListTile, 'lamp'), findsOneWidget);

    await tester.tap(find.text('Clear recent searches'));
    await tester.pumpAndSettle();

    expect(find.text('Recent searches'), findsNothing);
    expect(
      await tester.runAsync(
        () => container.read(recentSearchesRepositoryProvider).load(),
      ),
      isEmpty,
    );
  });

  testWidgets('AC-1 recent queries never leave the device', (tester) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter);
    await _openResults(tester, 'lamp');
    await tester.pageBack();
    await tester.pumpAndSettle();

    final paths = adapter.requests.map((r) => r.path).toSet();
    expect(
      paths.where((p) => p.contains('search') || p.contains('recent')),
      isEmpty,
    );
  });

  testWidgets('AC-1 blank query does not open results', (tester) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter);
    final before = _products(adapter).length;
    await _openResults(tester, '   ');

    expect(find.byType(SearchScreen), findsOneWidget);
    expect(_products(adapter).length, before);
  });

  testWidgets('AC-2 filter sheet shows the category tree and filters by it', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, size: tallPhone);
    await _openResults(tester, 'lamp');
    await _openSheet(tester);

    expect(find.text('All categories'), findsOneWidget);
    expect(find.text('Category 1'), findsOneWidget);
    expect(find.text('Sub 1'), findsOneWidget);
    expect(find.text('Sub 2'), findsOneWidget);

    await tester.tap(find.text('Sub 1'));
    await tester.pumpAndSettle();
    await _applySheet(tester);

    final req = _products(adapter).last;
    expect(req.queryParameters['q'], 'lamp');
    expect(req.queryParameters['category'], 's1');
    expect(find.text('Filter (1)'), findsOneWidget);
    expect(find.widgetWithText(InputChip, 'Sub 1'), findsOneWidget);
  });

  testWidgets('AC-2 price heading names the active currency', (tester) async {
    await pumpBrowseApp(tester, size: tallPhone);
    await _openResults(tester, 'lamp');
    await _openSheet(tester);

    expect(find.textContaining('EUR'), findsWidgets);
  });

  testWidgets('AC-2 "Show N results" previews the first page count', (
    tester,
  ) async {
    await pumpBrowseApp(tester, size: tallPhone);
    await _openResults(tester, 'lamp');
    await _openSheet(tester);
    // The default fake returns 3 items and a next cursor.
    expect(find.text('Show 3+ results'), findsOneWidget);
  });

  testWidgets('AC-2 "Show N results" counts a single last page exactly', (
    tester,
  ) async {
    await pumpBrowseApp(
      tester,
      size: tallPhone,
      adapter: FakeApiAdapter(
        (r) => r.path == '/products'
            ? (
                status: 200,
                body: {
                  'items': [productJson('p1')],
                  'next_cursor': null,
                },
              )
            : defaultHandler(r),
      ),
    );
    await _openResults(tester, 'lamp');
    await _openSheet(tester);
    expect(find.text('Show 1 result'), findsOneWidget);
  });

  testWidgets('AC-2 "Clear all" removes every filter but keeps the query', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, size: tallPhone);
    await _openResults(tester, 'lamp');
    await _openSheet(tester);
    await tester.tap(find.text('Sub 1'));
    await tester.tap(find.text('3★ & up'));
    await tester.enterText(find.widgetWithText(TextField, 'Min'), '5');
    await tester.pumpAndSettle();
    await _applySheet(tester);
    expect(find.text('Filter (3)'), findsOneWidget);

    await _openSheet(tester);
    await tester.tap(find.text('Clear all'));
    await tester.pumpAndSettle();
    expect(
      tester
          .widget<TextField>(find.widgetWithText(TextField, 'Min'))
          .controller!
          .text,
      isEmpty,
    );
    final before = _products(adapter).length;
    await _applySheet(tester);

    // The unfiltered first page of "lamp" is served from the cache; any
    // request made now must carry the query and no filter.
    for (final r in _products(adapter).skip(before)) {
      expect(r.queryParameters['q'], 'lamp');
      for (final k in [
        'category',
        'min_rating',
        'min_price_minor',
        'max_price_minor',
      ]) {
        expect(r.queryParameters.containsKey(k), isFalse, reason: k);
      }
    }
    expect(find.text('Product p1'), findsOneWidget);
    expect(find.text('Filter'), findsOneWidget);
    expect(find.byType(InputChip), findsNothing);
  });

  testWidgets('AC-2 dismissing the sheet applies nothing', (tester) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, size: tallPhone);
    await _openResults(tester, 'lamp');
    await _openSheet(tester);
    await tester.tap(find.text('4★ & up'));
    await tester.pumpAndSettle();
    // Requests made while the sheet is open are "Show N" previews only.
    final before = _products(adapter).length;
    await tester.tapAt(const Offset(10, 10));
    await tester.pumpAndSettle();

    expect(find.text('Filter'), findsOneWidget);
    expect(find.byType(InputChip), findsNothing);
    expect(
      _products(
        adapter,
      ).skip(before).where((r) => r.queryParameters.containsKey('min_rating')),
      isEmpty,
    );
  });

  testWidgets('AC-3 each active filter is a chip that removes only itself', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, size: tallPhone);
    await _openResults(tester, 'lamp');
    await _openSheet(tester);
    await tester.tap(find.text('Category 1'));
    await tester.tap(find.text('4★ & up'));
    await tester.enterText(find.widgetWithText(TextField, 'Max'), '50');
    await tester.pumpAndSettle();
    await _applySheet(tester);
    expect(find.byType(InputChip), findsNWidgets(3));

    await tester.tap(find.byTooltip('Remove filter Category 1'));
    await tester.pumpAndSettle();

    final q = _products(adapter).last.queryParameters;
    expect(q.containsKey('category'), isFalse);
    expect(q['min_rating'], 4);
    expect(q['max_price_minor'], 5000);
    expect(find.byType(InputChip), findsNWidgets(2));
    expect(find.text('Filter (2)'), findsOneWidget);
  });

  testWidgets('AC-3 filters with no matches show the search empty state', (
    tester,
  ) async {
    await pumpBrowseApp(
      tester,
      size: tallPhone,
      adapter: FakeApiAdapter(
        (r) => r.path == '/products' && r.queryParameters['min_rating'] == 4
            ? (status: 200, body: {'items': <Object?>[], 'next_cursor': null})
            : defaultHandler(r),
      ),
    );
    await _openResults(tester, 'lamp');
    expect(find.text('Product p1'), findsOneWidget);
    await _openSheet(tester);
    await tester.tap(find.text('4★ & up'));
    await tester.pumpAndSettle();
    await _applySheet(tester);

    expect(find.text('Nothing matched that search'), findsOneWidget);
    // The chip stays so the guest can widen the search.
    expect(find.byTooltip('Remove filter 4★ & up'), findsOneWidget);
  });

  testWidgets('AC-2 price range uses the guest-chosen currency, not EUR', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    final container = await pumpBrowseApp(
      tester,
      adapter: adapter,
      size: tallPhone,
    );
    // The device region is ES (EUR); the guest overrides it (story 3-5).
    expect(
      await container
          .read(currencyOverrideProvider.notifier)
          .set(DisplayCurrency.usd),
      isTrue,
    );
    await tester.pumpAndSettle();
    await _openResults(tester, 'lamp');
    await _openSheet(tester);

    expect(find.text('Price (USD)'), findsOneWidget);
    expect(find.textContaining('EUR'), findsNothing);
    await tester.enterText(find.widgetWithText(TextField, 'Min'), '10');
    await tester.enterText(find.widgetWithText(TextField, 'Max'), '50');
    await tester.pumpAndSettle();
    await _applySheet(tester);

    final req = _products(adapter).last;
    expect(req.queryParameters['currency'], 'USD');
    expect(req.queryParameters['min_price_minor'], 1000);
    expect(req.queryParameters['max_price_minor'], 5000);
    // The chip shows the bounds as typed, in dollars, with no conversion.
    expect(find.byType(InputChip), findsOneWidget);
    expect(find.textContaining(r'$10.00'), findsOneWidget);
    expect(find.textContaining(r'$50.00'), findsOneWidget);
  });
}
