// Regression tests for the story 1-7 review patches (T-6): shadows and scrims
// darken in both themes, and the iOS tab bar takes its colours from the
// palette with readable contrast (AC-1, AC-2, AC-5).
import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/app.dart';
import 'package:simian/core/ui/adaptive/adaptive_widgets.dart';
import 'package:simian/core/ui/theme/contrast.dart';
import 'package:simian/core/ui/theme/simian_palette.dart';
import 'package:simian/core/ui/theme/simian_theme.dart';

Color _opaque(Color c) => c.withValues(alpha: 1);

void main() {
  final darkInk = SimianPalette.light.inkPrimary;

  group('AC-1 shadows and scrims darken in both themes', () {
    for (final (name, theme) in [
      ('light', SimianTheme.light()),
      ('dark', SimianTheme.dark()),
    ]) {
      test('AC-1 $name shadow and scrim use the dark ink', () {
        expect(theme.colorScheme.shadow, darkInk);
        expect(theme.colorScheme.scrim, darkInk);
      });

      test('AC-1 $name bottom sheet barrier is a translucent dark ink', () {
        final barrier = theme.bottomSheetTheme.modalBarrierColor!;
        expect(_opaque(barrier), _opaque(darkInk));
        expect(barrier.a, lessThan(1));
        expect(barrier.a, greaterThan(0));
      });
    }

    test('AC-1 dark scrim is a near-black, not the cream dark ink', () {
      // The bug: dark ink-primary is cream, so the dark scrim lightened.
      final scrim = SimianTheme.dark().colorScheme.scrim;
      expect(scrim, isNot(SimianPalette.dark.inkPrimary));
      expect(relativeLuminance(scrim), lessThan(0.05));
    });
  });

  group('AC-5 iOS tab bar colours come from the palette', () {
    for (final (brightness, palette) in [
      (Brightness.light, SimianPalette.light),
      (Brightness.dark, SimianPalette.dark),
    ]) {
      testWidgets(
        'AC-5 AC-2 ${brightness.name} CupertinoTabBar uses palette colours '
        'with AA contrast',
        (tester) async {
          tester.platformDispatcher.platformBrightnessTestValue = brightness;
          addTearDown(
            tester.platformDispatcher.clearPlatformBrightnessTestValue,
          );
          tester.view.physicalSize = const Size(400, 800);
          tester.view.devicePixelRatio = 1;
          addTearDown(tester.view.reset);
          await tester.pumpWidget(const ProviderScope(child: SimianApp()));
          await tester.pumpAndSettle();

          final bar = tester.widget<CupertinoTabBar>(
            find.byType(CupertinoTabBar),
          );
          expect(bar.activeColor, palette.primary);
          expect(bar.inactiveColor, palette.inkSecondary);
          expect(bar.backgroundColor, palette.surfaceBase);
          for (final fg in [bar.activeColor!, bar.inactiveColor]) {
            expect(
              contrastRatio(fg, bar.backgroundColor!),
              greaterThanOrEqualTo(wcagAaRatio),
              reason: '$fg on ${bar.backgroundColor}',
            );
          }
        },
        variant: TargetPlatformVariant.only(TargetPlatform.iOS),
      );
    }
  });

  group('AC-5 adaptive widget details', () {
    Future<void> pump(WidgetTester tester, TargetPlatform platform) =>
        tester.pumpWidget(
          MaterialApp(
            theme: SimianTheme.light().copyWith(platform: platform),
            home: const Scaffold(
              body: Center(
                child: AdaptiveProgressIndicator(semanticsLabel: 'Loading'),
              ),
            ),
          ),
        );

    for (final platform in [TargetPlatform.iOS, TargetPlatform.android]) {
      testWidgets('AC-5 ${platform.name} progress indicator keeps its label', (
        tester,
      ) async {
        final handle = tester.ensureSemantics();
        await pump(tester, platform);
        expect(find.bySemanticsLabel('Loading'), findsOneWidget);
        handle.dispose();
      });
    }

    testWidgets('AC-5 AC-1 Cupertino switch track is the theme primary', (
      tester,
    ) async {
      await tester.pumpWidget(
        MaterialApp(
          theme: SimianTheme.light().copyWith(platform: TargetPlatform.iOS),
          home: Center(child: AdaptiveSwitch(value: true, onChanged: (_) {})),
        ),
      );
      final sw = tester.widget<CupertinoSwitch>(find.byType(CupertinoSwitch));
      expect(sw.activeTrackColor, SimianPalette.light.primary);
    });
  });
}
