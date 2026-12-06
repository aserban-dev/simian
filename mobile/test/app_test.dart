import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/app.dart';
import 'package:simian/core/router/app_router.dart';

import 'features/browse_fakes.dart';

Future<ProviderContainer> _pumpApp(
  WidgetTester tester, {
  Size size = const Size(400, 800),
  Locale locale = const Locale('en'),
}) async {
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  tester.platformDispatcher.localesTestValue = [locale];
  addTearDown(tester.view.reset);
  addTearDown(tester.platformDispatcher.clearLocalesTestValue);
  // The Shop tab loads categories: answer from the fake API (T-3).
  final container = ProviderContainer(
    overrides: fakeOverrides(
      FakeApiAdapter(defaultHandler),
      FakeCacheManager(),
    ),
  );
  addTearDown(container.dispose);
  await tester.pumpWidget(
    UncontrolledProviderScope(container: container, child: const SimianApp()),
  );
  await tester.pumpAndSettle();
  return container;
}

String _location(ProviderContainer c) =>
    c.read(routerProvider).routerDelegate.currentConfiguration.uri.path;

void main() {
  testWidgets('AC-4 four tabs show and tapping one switches branch', (
    tester,
  ) async {
    final container = await _pumpApp(tester);
    expect(find.byType(NavigationBar), findsOneWidget);
    expect(find.byType(NavigationRail), findsNothing);
    for (final label in ['Shop', 'Basket', 'Orders', 'Profile']) {
      expect(
        find.descendant(
          of: find.byType(NavigationBar),
          matching: find.text(label),
        ),
        findsOneWidget,
      );
    }
    expect(_location(container), '/shop');

    await tester.tap(find.text('Orders'));
    await tester.pumpAndSettle();
    expect(_location(container), '/orders');
  });

  testWidgets('AC-4 at 1000 dp width a NavigationRail shows', (tester) async {
    final container = await _pumpApp(tester, size: const Size(1000, 800));
    expect(find.byType(NavigationRail), findsOneWidget);
    expect(find.byType(NavigationBar), findsNothing);

    await tester.tap(find.text('Basket'));
    await tester.pumpAndSettle();
    expect(_location(container), '/basket');
  });

  testWidgets('AC-4 at exactly 840 dp a NavigationRail shows', (tester) async {
    await _pumpApp(tester, size: const Size(840, 800));
    expect(find.byType(NavigationRail), findsOneWidget);
    expect(find.byType(NavigationBar), findsNothing);
  });

  testWidgets('AC-4 at 839 dp a NavigationBar shows', (tester) async {
    await _pumpApp(tester, size: const Size(839, 800));
    expect(find.byType(NavigationBar), findsOneWidget);
    expect(find.byType(NavigationRail), findsNothing);
  });

  testWidgets('AC-3 Spanish tab labels', (tester) async {
    await _pumpApp(tester, locale: const Locale('es'));
    for (final label in ['Tienda', 'Cesta', 'Pedidos', 'Perfil']) {
      expect(
        find.descendant(
          of: find.byType(NavigationBar),
          matching: find.text(label),
        ),
        findsOneWidget,
      );
    }
  });

  testWidgets('AC-3 an unsupported locale falls back to English', (
    tester,
  ) async {
    await _pumpApp(tester, locale: const Locale('fr'));
    for (final label in ['Shop', 'Basket', 'Orders', 'Profile']) {
      expect(
        find.descendant(
          of: find.byType(NavigationBar),
          matching: find.text(label),
        ),
        findsOneWidget,
      );
    }
  });
}
