// Story 3-8 (FR-45, NFR-A2): coverage added by Eufrosina (QA) for the
// branches the implementation left untested (spec `deferred` list).
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:go_router/go_router.dart';
import 'package:simian/features/catalogue/ui/home_screen.dart';
import 'package:simian/features/catalogue/ui/product_card.dart';
import 'package:simian/features/product/ui/product_detail_screen.dart';

import 'browse_fakes.dart';

void _textScale(WidgetTester tester, double scale) {
  tester.platformDispatcher.textScaleFactorTestValue = scale;
  addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
}

Future<void> _openListing(
  WidgetTester tester,
  Size size, {
  double textScale = 1,
}) async {
  _textScale(tester, textScale);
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
  testWidgets('AC-1: a wide tablet listing pane shows 3 columns', (
    tester,
  ) async {
    await _openListing(tester, const Size(1800, 1100));
    expect(find.byType(NavigationRail), findsOneWidget);
    expect(_columns(tester), 3);
  });

  testWidgets(
    'AC-1: tablet portrait at medium width shows 4 columns, no rail',
    (tester) async {
      await _openListing(tester, const Size(800, 1200));
      expect(find.byType(NavigationRail), findsNothing);
      expect(_columns(tester), 4);
    },
  );

  testWidgets('AC-2: medium-landscape tablet uses master-detail', (
    tester,
  ) async {
    await _openListing(tester, const Size(800, 700));
    expect(find.text('Select a product to see its details'), findsOneWidget);
    await tester.ensureVisible(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p2'));
    await tester.pumpAndSettle();
    expect(find.byType(ProductDetailView), findsOneWidget);
    expect(_location(tester), '/shop/listing/c2');
  });

  testWidgets('AC-2: a second tap replaces the product in the pane', (
    tester,
  ) async {
    await _openListing(tester, const Size(1200, 800));
    await tester.ensureVisible(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.ensureVisible(find.text('Product p1'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p1'));
    await tester.pumpAndSettle();
    expect(find.text('Description of p1'), findsOneWidget);
    expect(find.text('Description of p2'), findsNothing);
    expect(_location(tester), '/shop/listing/c2');
  });

  testWidgets('AC-3: rotating out of master-detail keeps the open product', (
    tester,
  ) async {
    await _openListing(tester, const Size(1200, 800));
    await tester.ensureVisible(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p2'));
    await tester.pumpAndSettle();
    tester.view.physicalSize = const Size(800, 1200);
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
    expect(_location(tester), '/shop/product/p2');
    expect(find.text('Description of p2'), findsOneWidget);
  });

  testWidgets('AC-3: rotating a phone keeps the listing and reflows it', (
    tester,
  ) async {
    await _openListing(tester, const Size(400, 800));
    expect(_columns(tester), 2);
    tester.view.physicalSize = const Size(800, 400);
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
    expect(_location(tester), '/shop/listing/c2');
    expect(_columns(tester), 3);
    expect(find.byType(NavigationBar), findsOneWidget);
  });

  testWidgets('AC-3: the rail stays clear of the notch and status bar', (
    tester,
  ) async {
    tester.view.padding = const FakeViewPadding(left: 44, top: 24, bottom: 20);
    addTearDown(tester.view.resetPadding);
    await _openListing(tester, const Size(1200, 800));
    final rail = tester.getRect(find.byType(NavigationRail));
    expect(rail.left, greaterThanOrEqualTo(44));
    expect(rail.top, greaterThanOrEqualTo(24));
    expect(rail.bottom, lessThanOrEqualTo(800 - 20));
  });

  testWidgets('AC-3: the detail pane stays clear of the right inset', (
    tester,
  ) async {
    tester.view.padding = const FakeViewPadding(left: 44, right: 44);
    addTearDown(tester.view.resetPadding);
    await _openListing(tester, const Size(1200, 800));
    await tester.ensureVisible(find.text('Product p2'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Product p2'));
    await tester.pumpAndSettle();
    final pane = tester.getRect(find.byType(ProductDetailView));
    expect(pane.right, lessThanOrEqualTo(1200 - 44));
    for (final e in find.byType(ProductCard).evaluate()) {
      expect(
        tester.getRect(find.byWidget(e.widget)).left,
        greaterThanOrEqualTo(44),
      );
    }
  });

  testWidgets('AC-3: home category tiles stay outside side insets', (
    tester,
  ) async {
    tester.view.padding = const FakeViewPadding(left: 44, right: 44);
    addTearDown(tester.view.resetPadding);
    await pumpBrowseApp(tester, size: const Size(800, 400));
    final tiles = find.byType(CategoryTile).evaluate();
    expect(tiles, isNotEmpty);
    for (final e in tiles) {
      final box = tester.getRect(find.byWidget(e.widget));
      expect(box.left, greaterThanOrEqualTo(44));
      expect(box.right, lessThanOrEqualTo(800 - 44));
    }
  });

  testWidgets('AC-3: subcategory rows stay outside side insets', (
    tester,
  ) async {
    tester.view.padding = const FakeViewPadding(left: 44, right: 44);
    addTearDown(tester.view.resetPadding);
    await pumpBrowseApp(tester, size: const Size(800, 400));
    await tester.ensureVisible(find.text('Category 1'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Category 1'));
    await tester.pumpAndSettle();
    for (final e in find.byType(ListTile).evaluate()) {
      final box = tester.getRect(find.byWidget(e.widget));
      expect(box.left, greaterThanOrEqualTo(44));
      expect(box.right, lessThanOrEqualTo(800 - 44));
    }
  });

  testWidgets('AC-4: the tablet listing pane is one column at text scale 2', (
    tester,
  ) async {
    await _openListing(tester, const Size(1200, 800), textScale: 2);
    expect(_columns(tester), 1);
  });

  testWidgets('AC-4: tablet portrait halves to 2 columns at text scale 2', (
    tester,
  ) async {
    await _openListing(tester, const Size(700, 1000), textScale: 2);
    expect(_columns(tester), 2);
  });

  for (final size in const [
    Size(400, 800),
    Size(800, 400),
    Size(700, 1000),
    Size(1200, 800),
  ]) {
    testWidgets('AC-3/AC-4: home and subcategory fit at $size, text scale 2', (
      tester,
    ) async {
      _textScale(tester, 2);
      await pumpBrowseApp(tester, size: size);
      expect(tester.takeException(), isNull);
      expect(find.text('Category 1'), findsOneWidget);
      await tester.ensureVisible(find.text('Category 1'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Category 1'));
      await tester.pumpAndSettle();
      expect(tester.takeException(), isNull);
      expect(find.text('Sub 1'), findsOneWidget);
      expect(find.text('Sub 2'), findsOneWidget);
    });
  }

  testWidgets('AC-4: the rail scrolls instead of overflowing at text scale 2', (
    tester,
  ) async {
    _textScale(tester, 2);
    await pumpBrowseApp(tester, size: const Size(900, 600));
    expect(tester.takeException(), isNull);
    expect(find.byType(NavigationRail), findsOneWidget);
    await tester.ensureVisible(find.text('Profile').last);
    await tester.pumpAndSettle();
    await tester.tap(find.text('Profile').last);
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });
}
