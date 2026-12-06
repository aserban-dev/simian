import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/api/simian_client.dart';
import 'package:simian/core/router/app_router.dart';

import '../browse_fakes.dart';

void main() {
  testWidgets('AC-4 swiping the carousel moves "1 of 4" to "2 of 4"; '
      'name, description, price and rating show', (tester) async {
    final adapter = FakeApiAdapter(defaultHandler);
    final cache = FakeCacheManager();
    final container = await pumpBrowseApp(
      tester,
      adapter: adapter,
      cache: cache,
    );
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();

    expect(find.text('1 of 4'), findsOneWidget);
    expect(find.text('Product p1'), findsWidgets);
    expect(find.text('Description of p1'), findsOneWidget);
    expect(find.text('€19.99'), findsOneWidget);
    expect(find.text('€24.99'), findsOneWidget);
    expect(find.text('-20%'), findsOneWidget);
    expect(find.text('4.5 (12)'), findsOneWidget);
    expect(adapter.requests.last.path, '/products/p1');

    await tester.drag(find.byType(PageView), const Offset(-300, 0));
    await tester.pumpAndSettle();
    expect(find.text('2 of 4'), findsOneWidget);
  });

  testWidgets('AC-5 the carousel requests detail_path with alt_text labels', (
    tester,
  ) async {
    final semantics = tester.ensureSemantics();
    final cache = FakeCacheManager();
    final container = await pumpBrowseApp(tester, cache: cache);
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();

    expect(cache.urls, contains('${cdnBase}detail/p1-1.jpg'));
    expect(cache.urls.where((u) => u.contains('thumb/p1')), isEmpty);
    expect(find.bySemanticsLabel('Alt p1-1'), findsOneWidget);
    expect(find.byType(CdnImagePlaceholder), findsOneWidget);
    semantics.dispose();
  });

  testWidgets('AC-5 a failed carousel image shows the fallback', (
    tester,
  ) async {
    final container = await pumpBrowseApp(
      tester,
      cache: FakeCacheManager(mode: FakeImageMode.fail),
    );
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();
    expect(find.byType(CdnImageFallback), findsOneWidget);
    expect(find.text('Description of p1'), findsOneWidget);
  });

  testWidgets('AC-6 Spanish detail shows 19,99 €', (tester) async {
    final container = await pumpBrowseApp(tester, locale: const Locale('es'));
    container.read(routerProvider).push('/shop/product/p1');
    await tester.pumpAndSettle();
    expect(find.text('19,99 €'), findsOneWidget);
    expect(find.text('1 de 4'), findsOneWidget);
  });
}
