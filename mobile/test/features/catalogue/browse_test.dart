import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/api/simian_client.dart';
import 'package:simian/core/router/app_router.dart';
import 'package:simian/features/catalogue/ui/home_screen.dart';
import 'package:simian/features/catalogue/ui/listing_screen.dart';
import 'package:simian/features/catalogue/ui/product_card.dart';

import '../browse_fakes.dart';

void main() {
  testWidgets('AC-1 /shop shows 8 category tiles and no sign-in UI', (
    tester,
  ) async {
    final adapter = FakeApiAdapter(defaultHandler);
    final cache = FakeCacheManager();
    final container = await pumpBrowseApp(
      size: tallPhone,
      tester,
      adapter: adapter,
      cache: cache,
    );
    expect(
      container
          .read(routerProvider)
          .routerDelegate
          .currentConfiguration
          .uri
          .path,
      '/shop',
    );
    expect(find.byType(CategoryTile), findsNWidgets(8));
    expect(find.byType(CdnImageView), findsNWidgets(8));
    for (var i = 1; i <= 8; i++) {
      expect(find.text('Category $i'), findsOneWidget);
    }
    expect(
      find.textContaining(RegExp('sign in', caseSensitive: false)),
      findsNothing,
    );
    expect(adapter.requests.single.queryParameters['lang'], 'en');
    expect(cache.urls, contains('${cdnBase}thumb/c1.jpg'));
  });

  testWidgets('AC-1 Spanish device asks the API for lang=es', (tester) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter, locale: const Locale('es'));
    expect(adapter.requests.single.queryParameters['lang'], 'es');
  });

  testWidgets('AC-2 category with children shows subcategories, leaf lists '
      'every product once and ends', (tester) async {
    final adapter = FakeApiAdapter(defaultHandler);
    await pumpBrowseApp(tester, adapter: adapter);

    await tester.tap(find.text('Category 1'));
    await tester.pumpAndSettle();
    expect(find.text('Sub 1'), findsOneWidget);
    expect(find.text('Sub 2'), findsOneWidget);

    await tester.tap(find.text('Sub 1'));
    await tester.pumpAndSettle();
    final products = adapter.requests.where((r) => r.path == '/products');
    expect(products.map((r) => r.queryParameters['category']), ['s1', 's1']);
    expect(products.map((r) => r.queryParameters['cursor']), [null, 'c1']);

    await tester.dragUntilVisible(
      find.text("That's everything"),
      find.byType(CustomScrollView),
      const Offset(0, -300),
    );
    await tester.pumpAndSettle();
    expect(find.text("That's everything"), findsOneWidget);
    for (final id in ['p1', 'p2', 'p3', 'p4']) {
      expect(
        find.byKey(ValueKey(id), skipOffstage: false),
        findsOneWidget,
        reason: id,
      );
    }
    expect(find.byType(ProductCardSkeleton), findsNothing);
  });

  testWidgets('AC-2 a leaf top category opens the listing directly', (
    tester,
  ) async {
    await pumpBrowseApp(tester);
    await tester.tap(find.text('Category 2'));
    await tester.pumpAndSettle();
    expect(find.byType(ListingScreen), findsOneWidget);
    expect(find.byType(ProductCard), findsWidgets);
  });

  testWidgets('AC-2 skeleton cards show while a page loads', (tester) async {
    final page = Completer<FakeResponse>();
    final adapter = FakeApiAdapter(
      (r) => r.path == '/products' ? page.future : defaultHandler(r),
    );
    final container = await pumpBrowseApp(tester, adapter: adapter);
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pump();
    await tester.pump();
    expect(find.byType(ProductCardSkeleton), findsWidgets);
    expect(find.byType(ProductCard), findsNothing);
    page.complete(productPage('c1'));
    await tester.pumpAndSettle();
    expect(find.byType(ProductCard), findsNWidgets(2));
    expect(find.byType(ProductCardSkeleton), findsNothing);
  });

  testWidgets('AC-2 a failed load shows Retry, and Retry reloads', (
    tester,
  ) async {
    var failCategories = true;
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/categories' && failCategories) {
        return (status: 500, body: {'code': 'internal'});
      }
      return defaultHandler(r);
    });
    await pumpBrowseApp(size: tallPhone, tester, adapter: adapter);
    expect(find.text('Retry'), findsOneWidget);
    expect(find.byType(CategoryTile), findsNothing);

    failCategories = false;
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.byType(CategoryTile), findsNWidgets(8));
  });

  testWidgets('AC-2 a failed page in a listing shows Retry and resumes', (
    tester,
  ) async {
    var failPage2 = true;
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/products' &&
          r.queryParameters['cursor'] == 'c1' &&
          failPage2) {
        throw DioException.connectionError(
          requestOptions: r,
          reason: 'offline',
        );
      }
      return defaultHandler(r);
    });
    final container = await pumpBrowseApp(tester, adapter: adapter);
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pumpAndSettle();
    await tester.dragUntilVisible(
      find.text('Retry'),
      find.byType(CustomScrollView),
      const Offset(0, -300),
    );
    expect(find.byType(ProductCard, skipOffstage: false), findsNWidgets(3));

    failPage2 = false;
    await tester.ensureVisible(find.text('Retry'));
    await tester.pump();
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    await tester.dragUntilVisible(
      find.text("That's everything"),
      find.byType(CustomScrollView),
      const Offset(0, -300),
    );
    expect(find.byKey(const ValueKey('p4'), skipOffstage: false), findsOne);
  });

  testWidgets('AC-3 discounted card shows every part in one semantics node', (
    tester,
  ) async {
    final semantics = tester.ensureSemantics();
    final adapter = FakeApiAdapter((r) {
      if (r.path == '/products') {
        return (
          status: 200,
          body: {
            'items': [
              productJson(
                'p1',
                price: 1999,
                original: 2499,
                discount: 20,
                average: 4.5,
                count: 12,
              ),
            ],
            'next_cursor': null,
          },
        );
      }
      return defaultHandler(r);
    });
    final container = await pumpBrowseApp(tester, adapter: adapter);
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pumpAndSettle();

    final card = find.byType(ProductCard);
    expect(card, findsOneWidget);
    Finder inCard(Finder f) => find.descendant(of: card, matching: f);
    expect(inCard(find.byType(CdnImageView)), findsOneWidget);
    expect(inCard(find.text('Product p1')), findsOneWidget);
    expect(inCard(find.text('€19.99')), findsOneWidget);
    final original = tester.widget<Text>(inCard(find.text('€24.99')));
    expect(original.style?.decoration, TextDecoration.lineThrough);
    expect(inCard(find.text('-20%')), findsOneWidget);
    expect(inCard(find.text('4.5 (12)')), findsOneWidget);

    final node = tester.getSemantics(card);
    expect(node.childrenCount, 0);
    for (final part in [
      'Product p1',
      'Price €19.99',
      'Was €24.99',
      '20% off',
      'Rated 4.5 out of 5 from 12 ratings',
      'Alt p1',
    ]) {
      expect(node.label, contains(part));
    }
    semantics.dispose();
  });

  testWidgets('AC-3 a product without ratings shows "No ratings yet"', (
    tester,
  ) async {
    final container = await pumpBrowseApp(tester);
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pumpAndSettle();
    expect(find.text('No ratings yet'), findsWidgets);
    expect(find.text('-20%'), findsNothing);
  });

  testWidgets('AC-5 lists request thumbnails; placeholder while loading', (
    tester,
  ) async {
    final cache = FakeCacheManager();
    final container = await pumpBrowseApp(
      size: tallPhone,
      tester,
      cache: cache,
    );
    expect(find.byType(CdnImagePlaceholder), findsNWidgets(8));
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pumpAndSettle();
    expect(cache.urls, contains('${cdnBase}thumb/p1.jpg'));
    expect(cache.urls.where((u) => u.contains('/detail/')), isEmpty);
  });

  testWidgets('AC-5 a failing image shows the fallback and the rest renders', (
    tester,
  ) async {
    await pumpBrowseApp(
      size: tallPhone,
      tester,
      cache: FakeCacheManager(mode: FakeImageMode.fail),
    );
    expect(find.byType(CdnImageFallback), findsNWidgets(8));
    expect(find.text('Category 8'), findsOneWidget);
  });

  testWidgets('AC-6 Spanish listing shows 19,99 €', (tester) async {
    final container = await pumpBrowseApp(tester, locale: const Locale('es'));
    container.read(routerProvider).push('/shop/listing/c2');
    await tester.pumpAndSettle();
    expect(find.text('19,99 €'), findsWidgets);
    expect(find.text('Aún sin valoraciones'), findsWidgets);
  });
}
