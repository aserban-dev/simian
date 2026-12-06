import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:simian/features/catalogue/ui/product_card.dart';
import 'package:simian/features/product/ui/product_detail_screen.dart';

import 'browse_fakes.dart';

Future<void> _openListing(
  WidgetTester tester,
  Size size, {
  double textScale = 1,
}) async {
  tester.platformDispatcher.textScaleFactorTestValue = textScale;
  addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
  await pumpBrowseApp(tester, size: size);
  await tester.ensureVisible(find.text('Category 2'));
  await tester.pumpAndSettle();
  await tester.tap(find.text('Category 2'));
  await tester.pumpAndSettle();
}

String _location(WidgetTester tester) =>
    GoRouter.of(tester.element(find.byType(Scaffold).first)).state.uri.path;

int _columns(WidgetTester tester) {
  final firstRowTop = tester.getTopLeft(find.byType(ProductCard).first).dy;
  return find
      .byType(ProductCard)
      .evaluate()
      .where(
        (e) => tester.getTopLeft(find.byWidget(e.widget)).dy == firstRowTop,
      )
      .length;
}

void main() {
  for (final c in const [
    (Size(400, 800), 2),
    (Size(800, 400), 3),
    (Size(700, 1000), 4),
    (Size(1200, 800), 2),
  ]) {
    testWidgets('AC-1: ${c.$2} columns at ${c.$1}', (tester) async {
      await _openListing(tester, c.$1);
      expect(_columns(tester), c.$2);
    });
  }

  for (final size in const [Size(800, 400), Size(900, 400), Size(700, 1000)]) {
    testWidgets('AC-2/AC-3: $size keeps the bottom bar and pushes detail', (
      tester,
    ) async {
      await _openListing(tester, size);
      expect(find.byType(NavigationRail), findsNothing);
      expect(find.byType(NavigationBar), findsOneWidget);
      await tester.dragUntilVisible(
        find.text('Product p2'),
        find.byType(CustomScrollView),
        const Offset(0, -100),
      );
      await tester.pumpAndSettle();
      await tester.ensureVisible(find.text('Product p2'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Product p2'));
      await tester.pumpAndSettle();
      expect(_location(tester), '/shop/product/p2');
    });
  }

  testWidgets('AC-2: a failed detail load shows Retry inside the pane', (
    tester,
  ) async {
    tester.platformDispatcher.textScaleFactorTestValue = 1;
    addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
    var failDetail = true;
    await pumpBrowseApp(
      tester,
      size: const Size(1200, 800),
      adapter: FakeApiAdapter((r) {
        if (failDetail && r.path == '/products/p2') {
          return (status: 500, body: {'code': 'internal'});
        }
        return defaultHandler(r);
      }),
    );
    await tester.ensureVisible(find.text('Category 2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Category 2'));
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p2'));
    await tester.pumpAndSettle();
    expect(find.text('Retry'), findsOneWidget);
    expect(_location(tester), '/shop/listing/c2');
    failDetail = false;
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('Description of p2'), findsOneWidget);
  });

  testWidgets('AC-2: tablet tap fills the detail pane, phone pushes', (
    tester,
  ) async {
    await _openListing(tester, const Size(1200, 800));
    expect(find.byType(NavigationRail), findsOneWidget);
    expect(find.text('Select a product to see its details'), findsOneWidget);
    await tester.ensureVisible(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p2'));
    await tester.pumpAndSettle();
    expect(find.byType(ProductDetailView), findsOneWidget);
    expect(find.text('Description of p2'), findsOneWidget);
    expect(_location(tester), '/shop/listing/c2');
    final node = tester.getSemantics(find.byType(ProductCard).at(1));
    expect(node.label, contains('Product p2'));
    expect(node.flagsCollection.isSelected, isTrue);
  });

  testWidgets('AC-2: phone tap pushes the detail route', (tester) async {
    await _openListing(tester, const Size(400, 800));
    expect(find.byType(NavigationRail), findsNothing);
    await tester.ensureVisible(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p2'));
    await tester.pumpAndSettle();
    expect(find.byType(ProductDetailScreen), findsOneWidget);
    expect(_location(tester), '/shop/product/p2');
  });

  for (final size in const [
    Size(800, 400),
    Size(700, 1000),
    Size(1000, 700),
    Size(400, 800),
    Size(1200, 800),
  ]) {
    for (final scale in const [1.0, 2.0]) {
      testWidgets('AC-3/AC-4: no overflow at $size, text scale $scale', (
        tester,
      ) async {
        await _openListing(tester, size, textScale: scale);
        expect(tester.takeException(), isNull);
        await tester.ensureVisible(find.text('Product p1'));
        await tester.pump();
        await tester.ensureVisible(find.text('Product p1'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('Product p1'));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
      });
    }
  }

  testWidgets('AC-4: phone at text scale 2 shows one column', (tester) async {
    await _openListing(tester, const Size(400, 800), textScale: 2);
    expect(_columns(tester), 1);
  });

  testWidgets('AC-3: listing content stays outside side insets', (
    tester,
  ) async {
    tester.view.padding = const FakeViewPadding(left: 44, right: 44);
    addTearDown(tester.view.resetPadding);
    await _openListing(tester, const Size(800, 400));
    for (final e in find.byType(ProductCard).evaluate()) {
      final box = tester.getRect(find.byWidget(e.widget));
      expect(box.left, greaterThanOrEqualTo(44));
      expect(box.right, lessThanOrEqualTo(800 - 44));
    }
  });
}
