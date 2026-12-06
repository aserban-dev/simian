import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/cache_then_network.dart';
import 'package:simian/features/catalogue/ui/listing_screen.dart';
import 'package:simian_api/simian_api.dart';

import '../browse_fakes.dart';

/// The categories JSON with every name prefixed by `Old `.
String _oldCategories() {
  final json = categoriesJson();
  for (final c in json['items']! as List) {
    final m = c as Map<String, Object?>;
    m['name'] = 'Old ${m['name']}';
  }
  return jsonEncode(json);
}

/// A store whose `categories:en` entry was fetched [age] before [fixedNow].
Future<AppDatabase> _seeded(WidgetTester tester, Duration age) async {
  final db = memoryDatabase();
  addTearDown(db.close);
  await CacheStore(
    db,
  ).put('categories:en', _oldCategories(), fixedNow.subtract(age));
  return db;
}

Never _offline(RequestOptions r) => throw DioException(
  requestOptions: r,
  type: DioExceptionType.connectionError,
);

void main() {
  testWidgets('AC-1 AC-4 a warm cache shows Home at once and tiles are '
      'tappable while the API never answers', (tester) async {
    final db = await _seeded(tester, const Duration(hours: 1));
    final never = Completer<FakeResponse>();
    final adapter = FakeApiAdapter((_) => never.future);
    await pumpBrowseApp(tester, adapter: adapter, db: db);
    expect(find.text('Old Category 1'), findsOneWidget);
    expect(adapter.requests, isEmpty);
    await tester.tap(find.text('Old Category 2'));
    // The listing's skeletons shimmer while the API never answers (story
    // 3-7), so the tree never settles: pump through the route transition.
    await tester.pump();
    await tester.pump(const Duration(seconds: 1));
    expect(find.byType(ListingScreen), findsOneWidget);
  });

  testWidgets('AC-1 an expired entry is replaced by the fetched categories '
      'and the row is upserted', (tester) async {
    final db = await _seeded(tester, cacheTtl);
    await pumpBrowseApp(tester, db: db);
    expect(find.text('Category 1'), findsOneWidget);
    expect(find.text('Old Category 1'), findsNothing);
    final row = await CacheStore(db).read('categories:en');
    expect(row!.fetchedAt, fixedNow);
    final saved = standardSerializers.deserializeWith(
      CategoryList.serializer,
      jsonDecode(row.body),
    )!;
    expect(saved.items.first.name, 'Category 1');
  });

  testWidgets('AC-2 an expired entry still shows when the API fails with a '
      'transport error', (tester) async {
    final db = await _seeded(tester, const Duration(days: 2));
    var down = true;
    final adapter = FakeApiAdapter(
      (r) => down ? _offline(r) : defaultHandler(r),
    );
    await pumpBrowseApp(tester, adapter: adapter, db: db);
    expect(find.text('Old Category 1'), findsOneWidget);
    expect(find.byKey(const Key('offline-banner')), findsOneWidget);
    expect(find.text('Retry'), findsNothing);
    // Back online: the next probe hides the banner (and stops the probes).
    down = false;
    await tester.pump(const Duration(seconds: 15));
    await tester.pumpAndSettle();
    expect(find.byKey(const Key('offline-banner')), findsNothing);
  });

  testWidgets('AC-2 pull to refresh fetches a fresh entry and shows the new '
      'data', (tester) async {
    final db = await _seeded(tester, const Duration(hours: 1));
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, db: db);
    expect(find.text('Old Category 1'), findsOneWidget);
    expect(adapter.requests, isEmpty);
    await tester.fling(find.text('Old Category 1'), const Offset(0, 400), 1000);
    await tester.pumpAndSettle();
    expect(adapter.requests.map((r) => r.path), ['/categories']);
    expect(find.text('Category 1'), findsOneWidget);
    expect(find.text('Old Category 1'), findsNothing);
  });

  testWidgets('AC-2 pull to refresh on a listing fetches the first page '
      'again', (tester) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter);
    await tester.tap(find.text('Category 2'));
    await tester.pumpAndSettle();
    expect(find.text('Product p1'), findsOneWidget);
    final before = adapter.requests.where((r) => r.path == '/products').length;
    await tester.fling(find.text('Product p1'), const Offset(0, 400), 1000);
    await tester.pumpAndSettle();
    final products = adapter.requests.where((r) => r.path == '/products');
    expect(products.length, greaterThan(before));
    expect(products.last.queryParameters['cursor'], isNull);
    expect(find.text('Product p1'), findsOneWidget);
  });
}
