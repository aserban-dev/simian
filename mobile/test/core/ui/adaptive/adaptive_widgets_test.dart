import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/app.dart';
import 'package:simian/core/ui/adaptive/adaptive_widgets.dart';
import 'package:simian/core/ui/theme/simian_theme.dart';

import '../../../features/browse_fakes.dart';

Future<void> _pump(WidgetTester tester, TargetPlatform platform) =>
    tester.pumpWidget(
      MaterialApp(
        theme: SimianTheme.light().copyWith(platform: platform),
        home: Scaffold(
          body: Column(
            children: [
              AdaptiveSwitch(value: true, onChanged: (_) {}),
              const AdaptiveProgressIndicator(),
            ],
          ),
        ),
      ),
    );

void main() {
  group('AC-5 adaptive widgets', () {
    for (final platform in [TargetPlatform.iOS, TargetPlatform.macOS]) {
      testWidgets('${platform.name} gets Cupertino widgets', (tester) async {
        await _pump(tester, platform);
        expect(find.byType(CupertinoSwitch), findsOneWidget);
        expect(find.byType(Switch), findsNothing);
        expect(find.byType(CupertinoActivityIndicator), findsOneWidget);
        expect(find.byType(CircularProgressIndicator), findsNothing);
      });
    }

    for (final platform in [TargetPlatform.android, TargetPlatform.fuchsia]) {
      testWidgets('${platform.name} gets Material widgets', (tester) async {
        await _pump(tester, platform);
        expect(find.byType(Switch), findsOneWidget);
        expect(find.byType(CupertinoSwitch), findsNothing);
        expect(find.byType(CircularProgressIndicator), findsOneWidget);
        expect(find.byType(CupertinoActivityIndicator), findsNothing);
      });
    }

    testWidgets('the switch reports changes', (tester) async {
      bool? changed;
      await tester.pumpWidget(
        MaterialApp(
          theme: SimianTheme.light().copyWith(platform: TargetPlatform.iOS),
          home: Center(
            child: AdaptiveSwitch(value: false, onChanged: (v) => changed = v),
          ),
        ),
      );
      await tester.tap(find.byType(AdaptiveSwitch));
      expect(changed, isTrue);
    });
  });

  group('AC-5 shell tab bar', () {
    Future<void> pumpApp(WidgetTester tester, Size size) async {
      tester.view.physicalSize = size;
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      // The Basket and Orders tabs read the session (story 4-5): wire the
      // fake API and store so no platform or network is touched (T-3).
      await tester.pumpWidget(
        ProviderScope(
          overrides: fakeOverrides(
            FakeApiAdapter(defaultHandler),
            FakeCacheManager(),
          ),
          child: const SimianApp(),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets(
      'iOS compact shows a CupertinoTabBar',
      (tester) async {
        await pumpApp(tester, const Size(400, 800));
        expect(find.byType(CupertinoTabBar), findsOneWidget);
        expect(find.byType(NavigationBar), findsNothing);
        await tester.tap(find.text('Orders'));
        await tester.pumpAndSettle();
        final bar = tester.widget<CupertinoTabBar>(
          find.byType(CupertinoTabBar),
        );
        expect(bar.currentIndex, 2);
      },
      variant: TargetPlatformVariant.only(TargetPlatform.iOS),
    );

    testWidgets(
      'iOS expanded keeps the navigation rail',
      (tester) async {
        await pumpApp(tester, const Size(1000, 800));
        expect(find.byType(NavigationRail), findsOneWidget);
        expect(find.byType(CupertinoTabBar), findsNothing);
      },
      variant: TargetPlatformVariant.only(TargetPlatform.iOS),
    );

    testWidgets(
      'Android compact shows a Material NavigationBar',
      (tester) async {
        await pumpApp(tester, const Size(400, 800));
        expect(find.byType(NavigationBar), findsOneWidget);
        expect(find.byType(CupertinoTabBar), findsNothing);
      },
      variant: TargetPlatformVariant.only(TargetPlatform.android),
    );
  });
}
