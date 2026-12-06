import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/store/cache_then_network.dart';
import 'package:simian/features/catalogue/domain/listing_query.dart';
import 'package:simian/features/search/data/recent_searches_repository.dart';
import 'package:simian_api/simian_api.dart' show ProductSort;

import '../browse_fakes.dart';

FakeResponse _empty(RequestOptions r) =>
    (status: 200, body: {'items': <Object?>[], 'next_cursor': null});

Future<void> _openResults(WidgetTester tester, String q) async {
  await tester.tap(find.byType(TextField));
  await tester.pumpAndSettle();
  await tester.enterText(find.byType(TextField), q);
  await tester.testTextInput.receiveAction(TextInputAction.search);
  await tester.pumpAndSettle();
}

void main() {
  test(
    'AC-1 recents are deduped, newest first, capped at 10, blank ignored',
    () async {
      final db = memoryDatabase();
      addTearDown(db.close);
      final repo = RecentSearchesRepository(CacheStore(db), () => fixedNow);
      await repo.add('lamp');
      await repo.add('  ');
      await repo.add('chair');
      await repo.add('LAMP');
      expect(await repo.load(), ['LAMP', 'chair']);
      for (var i = 0; i < 12; i++) {
        await repo.add('q$i');
      }
      final all = await repo.load();
      expect(all.length, maxRecentSearches);
      expect(all.first, 'q11');
      await repo.clear();
      expect(await repo.load(), isEmpty);
    },
  );

  test('AC-2 query cache key keeps the category-only shape', () {
    expect(
      const ListingQuery(categoryId: 'c1').cacheKey('en', null),
      'products:c1:en:',
    );
    expect(
      const ListingQuery(
        categoryId: 'c1',
        sort: ProductSort.rating,
      ).cacheKey('en', 'x'),
      isNot('products:c1:en:x'),
    );
    expect(
      const ListingQuery(
        categoryId: 'c1',
        rating: RatingFilter.fourUp,
      ).activeFilterCount,
      2,
    );
  });

  testWidgets('AC-1 submitting a query stores it and requests q', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    final container = await pumpBrowseApp(tester, adapter: adapter);
    await _openResults(tester, 'lamp');
    final req = adapter.requests.where((r) => r.path == '/products').last;
    expect(req.queryParameters['q'], 'lamp');
    expect(req.queryParameters.containsKey('sort'), isFalse);
    expect(req.queryParameters['lang'], 'en');
    expect(await container.read(recentSearchesRepositoryProvider).load(), [
      'lamp',
    ]);
  });

  testWidgets('AC-2 rating, price and sort are sent; chips remove', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, size: tallPhone);
    await _openResults(tester, 'lamp');

    await tester.tap(find.text('Filter'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('4★ & up'));
    await tester.enterText(find.widgetWithText(TextField, 'Min'), '10');
    await tester.enterText(find.widgetWithText(TextField, 'Max'), '50');
    await tester.pumpAndSettle();
    expect(find.textContaining('Show'), findsOneWidget);
    await tester.tap(find.byType(FilledButton));
    await tester.pumpAndSettle();

    final req = adapter.requests.where((r) => r.path == '/products').last;
    expect(req.queryParameters['min_rating'], 4);
    expect(req.queryParameters['min_price_minor'], 1000);
    expect(req.queryParameters['max_price_minor'], 5000);
    expect(req.queryParameters['currency'], 'EUR');
    expect(find.text('Filter (2)'), findsOneWidget);
    expect(find.byType(InputChip), findsNWidgets(2));

    await tester.tap(find.text('Sort: Newest'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Price: low to high'));
    await tester.pumpAndSettle();
    expect(
      adapter.requests
          .where((r) => r.path == '/products')
          .last
          .queryParameters['sort'],
      'price_asc',
    );

    await tester.tap(find.byTooltip('Remove filter 4★ & up'));
    await tester.pumpAndSettle();
    final after = adapter.requests.where((r) => r.path == '/products').last;
    expect(after.queryParameters.containsKey('min_rating'), isFalse);
    expect(find.text('Filter (1)'), findsOneWidget);
  });

  testWidgets('AC-2 min above max disables Show', (tester) async {
    await pumpBrowseApp(tester, size: tallPhone);
    await _openResults(tester, 'lamp');
    await tester.tap(find.text('Filter'));
    await tester.pumpAndSettle();
    await tester.enterText(find.widgetWithText(TextField, 'Min'), '50');
    await tester.enterText(find.widgetWithText(TextField, 'Max'), '10');
    await tester.pumpAndSettle();
    expect(
      tester.widget<FilledButton>(find.byType(FilledButton)).onPressed,
      isNull,
    );
  });

  testWidgets('AC-3 no results shows the search empty state', (tester) async {
    await pumpBrowseApp(
      tester,
      adapter: FakeApiAdapter(
        (r) => r.path == '/products' ? _empty(r) : defaultHandler(r),
      ),
    );
    await _openResults(tester, 'zzz');
    expect(find.text('Nothing matched that search'), findsOneWidget);
  });
}
