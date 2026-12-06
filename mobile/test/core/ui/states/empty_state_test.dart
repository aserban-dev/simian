// FR-43.AC-1: seven mascot empty states with their copy and one action.
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/l10n/app_localizations.dart';
import 'package:simian/core/ui/states/empty_state.dart';
import 'package:simian/core/ui/states/mascot.dart';

import 'states_harness.dart';

/// Spec §13, verbatim.
const _specCopy = {
  EmptyStateKind.guestBasket: (
    'Make an account to start filling a basket',
    'Create an account',
  ),
  EmptyStateKind.emptyBasket: (
    "Your basket's feeling lonely",
    'Browse products',
  ),
  EmptyStateKind.guestOrders: (
    'Your pretend parcels will show up here',
    'Create an account',
  ),
  EmptyStateKind.noOrders: ('No orders yet', 'Start shopping'),
  EmptyStateKind.emptyWishlist: ('Nothing saved yet', 'Browse products'),
  EmptyStateKind.noSearchResults: (
    'Nothing matched that search',
    'Clear filters',
  ),
  EmptyStateKind.noAddresses: ('Add a delivery address', 'Add address'),
};

void main() {
  test('FR-43.AC-1 there are exactly seven kinds', () {
    expect(EmptyStateKind.values, hasLength(7));
    expect(_specCopy.keys, EmptyStateKind.values);
  });

  for (final kind in EmptyStateKind.values) {
    testWidgets('FR-43.AC-1 ${kind.name} shows mascot, copy and action', (
      tester,
    ) async {
      var taps = 0;
      await pumpState(tester, EmptyState(kind: kind, onAction: () => taps++));
      final (message, action) = _specCopy[kind]!;
      expect(find.byType(Mascot), findsOneWidget);
      expect(
        find.byWidgetPredicate(
          (w) => w is CustomPaint && w.painter is MascotPainter,
        ),
        findsOneWidget,
      );
      expect(find.text(message), findsOneWidget);
      expect(find.widgetWithText(FilledButton, action), findsOneWidget);
      await tester.tap(find.text(action));
      expect(taps, 1);
      expect(tester.takeException(), isNull);
    });
  }

  testWidgets('FR-43.AC-1 Spanish copy is localised', (tester) async {
    final es = lookupAppLocalizations(const Locale('es'));
    final en = lookupAppLocalizations(const Locale('en'));
    for (final kind in EmptyStateKind.values) {
      await pumpState(
        tester,
        EmptyState(kind: kind, onAction: () {}),
        locale: const Locale('es'),
      );
      expect(find.text(kind.message(es)), findsOneWidget);
      expect(find.text(kind.actionLabel(es)), findsOneWidget);
      expect(kind.message(es), isNot(kind.message(en)));
    }
  });

  testWidgets('FR-43.AC-1 mascot and message form one semantics node', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    await pumpState(
      tester,
      EmptyState(kind: EmptyStateKind.noSearchResults, onAction: () {}),
    );
    expect(
      find.bySemanticsLabel(
        'Simian monkey looking through binoculars\nNothing matched that search',
      ),
      findsOneWidget,
    );
    expect(
      tester.getSemantics(find.text('Clear filters')),
      containsSemantics(isButton: true, label: 'Clear filters'),
    );
    handle.dispose();
  });

  testWidgets('FR-43.AC-1 every pose paints and is labelled', (tester) async {
    final handle = tester.ensureSemantics();
    final l10n = lookupAppLocalizations(const Locale('en'));
    final labels = {
      MascotPose.basket: l10n.mascotBasketLabel,
      MascotPose.parcel: l10n.mascotParcelLabel,
      MascotPose.binoculars: l10n.mascotBinocularsLabel,
      MascotPose.mapPin: l10n.mascotMapPinLabel,
    };
    for (final pose in MascotPose.values) {
      await pumpState(tester, Mascot(pose: pose));
      expect(tester.takeException(), isNull);
      expect(find.bySemanticsLabel(labels[pose]!), findsOneWidget);
    }
    handle.dispose();
  });

  testWidgets('FR-43.AC-1 mascot is 160 and shrinks at large text, min 96', (
    tester,
  ) async {
    Future<Size> sizeAt(double scale) async {
      await pumpState(
        tester,
        const Mascot(pose: MascotPose.basket),
        media: (m) => m.copyWith(textScaler: TextScaler.linear(scale)),
      );
      return tester.getSize(find.byType(CustomPaint).last);
    }

    expect(await sizeAt(1), const Size.square(160));
    expect(await sizeAt(1.25), const Size.square(128));
    expect(await sizeAt(2), const Size.square(96));
    expect(await sizeAt(0.8), const Size.square(160));
  });
}
