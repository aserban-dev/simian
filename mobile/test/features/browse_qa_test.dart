// Story 1-6 QA round 1 (Eufrosina (QA)): acceptance tests that close the
// gaps left by the developer tests. Names carry the AC ids (T-1); every
// request goes to the fake adapter (T-3).
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/api/simian_client.dart';
import 'package:simian/core/router/app_router.dart';
import 'package:simian/features/catalogue/ui/home_screen.dart';
import 'package:simian/features/catalogue/ui/product_card.dart';
import 'package:simian/features/product/ui/product_detail_screen.dart';

import 'browse_fakes.dart';

void main() {
  testWidgets('AC-1 category names are the localised names the API returns '
      'for the device language', (tester) async {
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/categories' && r.queryParameters['lang'] == 'es') {
        final body = categoriesJson();
        for (final c in body['items']! as List) {
          final m = c as Map<String, Object?>;
          m['name'] = (m['name']! as String).replaceFirst(
            'Category',
            'Categoría',
          );
        }
        return (status: 200, body: body);
      }
      return defaultHandler(r);
    });
    await pumpBrowseApp(
      tester,
      adapter: adapter,
      size: tallPhone,
      locale: const Locale('es'),
    );
    expect(find.byType(CategoryTile), findsNWidgets(8));
    expect(find.text('Categoría 1'), findsOneWidget);
    expect(find.text('Category 1'), findsNothing);
  });

  testWidgets('AC-3 tapping a card opens that product\'s detail', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    final container = await pumpBrowseApp(tester, adapter: adapter);
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pumpAndSettle();

    await tester.tap(find.byKey(const ValueKey('p2')));
    await tester.pumpAndSettle();
    expect(find.byType(ProductDetailScreen), findsOneWidget);
    expect(adapter.requests.last.path, '/products/p2');
    expect(find.text('Description of p2'), findsOneWidget);
  });

  testWidgets('AC-4 swiping twice shows "3 of 4", and swiping back "2 of 4"', (
    tester,
  ) async {
    final container = await pumpBrowseApp(tester);
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();

    for (final label in ['2 of 4', '3 of 4']) {
      await tester.drag(find.byType(PageView), const Offset(-300, 0));
      await tester.pumpAndSettle();
      expect(find.text(label), findsOneWidget);
    }
    await tester.drag(find.byType(PageView), const Offset(300, 0));
    await tester.pumpAndSettle();
    expect(find.text('2 of 4'), findsOneWidget);
  });

  testWidgets('AC-4 a failed detail load shows Retry, and Retry reloads', (
    tester,
  ) async {
    var fail = true;
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/products/p1' && fail) {
        return (status: 500, body: {'code': 'internal'});
      }
      return defaultHandler(r);
    });
    final container = await pumpBrowseApp(tester, adapter: adapter);
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();
    expect(find.text('Retry'), findsOneWidget);
    expect(find.byType(PageView), findsNothing);

    fail = false;
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('1 of 4'), findsOneWidget);
    expect(find.text('Description of p1'), findsOneWidget);
  });

  testWidgets('AC-5 a card whose product has no image shows the fallback and '
      'requests nothing', (tester) async {
    final cache = FakeCacheManager();
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/products') {
        return (
          status: 200,
          body: {
            'items': [productJson('p1')..remove('primary_image')],
            'next_cursor': null,
          },
        );
      }
      return defaultHandler(r);
    });
    final container = await pumpBrowseApp(
      tester,
      adapter: adapter,
      cache: cache,
    );
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pumpAndSettle();

    final card = find.byType(ProductCard);
    expect(card, findsOneWidget);
    expect(
      find.descendant(of: card, matching: find.byType(CdnImageFallback)),
      findsOneWidget,
    );
    expect(cache.urls.where((u) => u.contains('p1')), isEmpty);
    expect(find.text('Product p1'), findsOneWidget);
  });

  testWidgets('AC-5 a product with no detail images shows the fallback and '
      'no position label', (tester) async {
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/products/p1') {
        return (
          status: 200,
          body: productDetailJson('p1')..['images'] = <Object>[],
        );
      }
      return defaultHandler(r);
    });
    final container = await pumpBrowseApp(tester, adapter: adapter);
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();
    expect(find.byType(CdnImageFallback), findsOneWidget);
    expect(find.textContaining(RegExp(r'^\d+ of \d+$')), findsNothing);
    expect(find.text('Description of p1'), findsOneWidget);
  });

  testWidgets('AC-6 detail prices come from *_eur_minor, not a converted '
      'field', (tester) async {
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/products/p1') {
        return (
          status: 200,
          body: {
            ...productDetailJson('p1'),
            'price_eur_minor': 123456,
            'original_price_eur_minor': 150000,
          },
        );
      }
      return defaultHandler(r);
    });
    final container = await pumpBrowseApp(tester, adapter: adapter);
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();
    expect(find.text('€1,234.56'), findsOneWidget);
    expect(find.text('€1,500.00'), findsOneWidget);
  });
}
