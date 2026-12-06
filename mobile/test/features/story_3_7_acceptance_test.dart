// Story 3-7-errors-empty-states acceptance tests (T-1). Each name carries the
// story criterion (AC-1..AC-3); the FR-42/FR-43 unit and widget tests in
// test/core/errors and test/core/ui/states cover the same criteria at unit
// level. These fill the gaps: the remaining transport types, the
// single-mapper rule, more failures on real screens, and the product card
// skeleton under Reduce Motion.
import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/connectivity/connectivity.dart';
import 'package:simian/core/errors/app_error_code.dart';
import 'package:simian/core/errors/error_mapper.dart';
import 'package:simian/core/l10n/app_localizations.dart';
import 'package:simian/core/router/app_router.dart';
import 'package:simian/core/ui/states/empty_state.dart';
import 'package:simian/core/ui/states/skeleton.dart';
import 'package:simian/features/catalogue/ui/home_screen.dart';
import 'package:simian/features/catalogue/ui/listing_screen.dart';
import 'package:simian/features/catalogue/ui/product_card.dart';

import '../core/ui/states/states_harness.dart';
import 'browse_fakes.dart';

final _request = RequestOptions(path: '/x');
const _locales = [Locale('en'), Locale('es')];

void main() {
  group('3-7 AC-1 one mapper, unknown → generic retry', () {
    test('3-7 AC-1 remaining transport types map to unknown', () {
      for (final t in [
        DioExceptionType.badCertificate,
        DioExceptionType.transformTimeout,
        DioExceptionType.unknown,
        DioExceptionType.cancel,
      ]) {
        expect(
          appErrorCodeOf(DioException(requestOptions: _request, type: t)),
          AppErrorCode.unknown,
          reason: t.name,
        );
      }
    });

    test('3-7 AC-1 an unknown code shows the generic retry copy', () {
      for (final locale in _locales) {
        final l10n = lookupAppLocalizations(locale);
        final code = appErrorCodeOf(
          DioException.badResponse(
            statusCode: 418,
            requestOptions: _request,
            response: Response(
              requestOptions: _request,
              statusCode: 418,
              data: {'code': 'teapot'},
            ),
          ),
        );
        expect(errorMessage(l10n, code), l10n.errorGeneric);
        expect(retryLikelyHelps(code), isTrue);
      }
    });

    test('3-7 AC-1 copy never echoes the wire code', () {
      for (final locale in _locales) {
        final l10n = lookupAppLocalizations(locale);
        for (final code in AppErrorCode.values) {
          final message = errorMessage(l10n, code);
          expect(message.trim(), isNotEmpty, reason: code.name);
          if (code.problemCode != null) {
            expect(message, isNot(contains(code.problemCode!)));
          }
        }
      }
    });

    test('3-7 AC-1 no file outside lib/core/errors maps errors itself', () {
      final offenders = <String>[];
      final pattern = RegExp(
        r"DioExceptionType\.|fromProblemCode|\[\s*'code'\s*\]",
      );
      for (final f in Directory('lib').listSync(recursive: true)) {
        if (f is! File || !f.path.endsWith('.dart')) continue;
        final path = f.path.replaceAll(r'\', '/');
        if (path.startsWith('lib/core/errors/')) continue;
        if (pattern.hasMatch(f.readAsStringSync())) offenders.add(path);
      }
      expect(offenders, isEmpty);
    });
  });

  group('3-7 AC-2 distinct copy with a way forward, inline', () {
    for (final locale in _locales) {
      testWidgets('3-7 AC-2 a 5xx on Home shows backend copy and Retry inline '
          '(${locale.languageCode})', (tester) async {
        final l10n = lookupAppLocalizations(locale);
        var failing = true;
        final adapter = FakeApiAdapter((r) {
          if (r.path == '/categories' && failing) {
            return (
              status: 503,
              body: {'code': 'unavailable', 'detail': 'pool exhausted db:5432'},
            );
          }
          return defaultHandler(r);
        });
        await pumpBrowseApp(
          tester,
          size: tallPhone,
          adapter: adapter,
          locale: locale,
        );
        expect(find.text(l10n.errorBackend), findsOneWidget);
        expect(find.textContaining('5432'), findsNothing);
        expect(find.textContaining('503'), findsNothing);
        expect(find.byType(Dialog), findsNothing);

        failing = false;
        await tester.tap(find.text(l10n.retry));
        await tester.pumpAndSettle();
        expect(find.byType(CategoryTile), findsNWidgets(8));
      });
    }

    testWidgets(
      '3-7 AC-2 an HTML 502 on Home shows backend copy, not generic',
      (tester) async {
        final l10n = lookupAppLocalizations(const Locale('en'));
        final adapter = FakeApiAdapter((r) {
          if (r.path == '/categories') {
            throw DioException.badResponse(
              statusCode: 502,
              requestOptions: r,
              response: Response(
                requestOptions: r,
                statusCode: 502,
                data: '<html><body>502 Bad Gateway nginx</body></html>',
              ),
            );
          }
          return defaultHandler(r);
        });
        await pumpBrowseApp(tester, size: tallPhone, adapter: adapter);
        expect(find.text(l10n.errorBackend), findsOneWidget);
        expect(find.text(l10n.errorGeneric), findsNothing);
        expect(find.textContaining('nginx'), findsNothing);
        expect(find.text(l10n.retry), findsOneWidget);
        expect(find.byType(Dialog), findsNothing);
      },
    );

    testWidgets('3-7 AC-2 a timeout on Home shows unreachable copy', (
      tester,
    ) async {
      final l10n = lookupAppLocalizations(const Locale('en'));
      final adapter = FakeApiAdapter((r) {
        if (r.path == '/categories') {
          throw DioException(
            requestOptions: r,
            type: DioExceptionType.receiveTimeout,
          );
        }
        return defaultHandler(r);
      });
      final container = await pumpBrowseApp(
        tester,
        size: tallPhone,
        adapter: adapter,
      );
      expect(find.text(l10n.errorUnreachable), findsOneWidget);
      expect(find.text(l10n.errorOffline), findsNothing);
      expect(find.text(l10n.retry), findsOneWidget);
      expect(find.byType(Dialog), findsNothing);
      // A timeout marks the backend offline (story 3-6); stop its probe timer.
      container.read(connectivityProvider.notifier).reportOnline();
    });

    testWidgets('3-7 AC-2 product detail offline shows copy and Retry inline', (
      tester,
    ) async {
      final l10n = lookupAppLocalizations(const Locale('en'));
      var offline = true;
      final adapter = FakeApiAdapter((r) {
        if (r.path.startsWith('/products/') && offline) {
          throw DioException.connectionError(requestOptions: r, reason: 'x');
        }
        return defaultHandler(r);
      });
      final container = await pumpBrowseApp(
        tester,
        size: tallPhone,
        adapter: adapter,
      );
      container.read(routerProvider).push('/shop/product/p1');
      await tester.pumpAndSettle();
      expect(find.text(l10n.errorOffline), findsOneWidget);
      expect(find.text(l10n.goHome), findsNothing);
      expect(find.byType(Dialog), findsNothing);

      offline = false;
      await tester.tap(find.text(l10n.retry));
      await tester.pumpAndSettle();
      expect(find.text(l10n.errorOffline), findsNothing);
      expect(find.text(l10n.retry), findsNothing);
    });

    testWidgets('3-7 AC-2 Spanish not-found offers Reintentar and Go to Home', (
      tester,
    ) async {
      final l10n = lookupAppLocalizations(const Locale('es'));
      final adapter = FakeApiAdapter((r) {
        if (r.path.startsWith('/products/')) {
          return (status: 404, body: {'code': 'not_found'});
        }
        return defaultHandler(r);
      });
      final container = await pumpBrowseApp(
        tester,
        size: tallPhone,
        adapter: adapter,
        locale: const Locale('es'),
      );
      container.read(routerProvider).push('/shop/product/missing');
      await tester.pumpAndSettle();
      expect(find.text(l10n.errorNotFound), findsOneWidget);
      expect(find.text(l10n.retry), findsOneWidget);
      await tester.tap(find.text(l10n.goHome));
      await tester.pumpAndSettle();
      expect(find.byType(HomeScreen), findsOneWidget);
    });
  });

  group('3-7 AC-3 empty states and skeletons', () {
    test('3-7 AC-3 the seven empty states have distinct copy (en, es)', () {
      for (final locale in _locales) {
        final l10n = lookupAppLocalizations(locale);
        final messages = EmptyStateKind.values.map((k) => k.message(l10n));
        expect(messages.toSet(), hasLength(7), reason: locale.languageCode);
        for (final k in EmptyStateKind.values) {
          expect(k.actionLabel(l10n).trim(), isNotEmpty);
        }
      }
    });

    testWidgets('3-7 AC-3 product card skeleton is still under Reduce Motion', (
      tester,
    ) async {
      await pumpState(
        tester,
        const SizedBox(width: 180, height: 320, child: ProductCardSkeleton()),
        media: (m) => m.copyWith(disableAnimations: true),
      );
      expect(find.byType(SkeletonBlock), findsWidgets);
      await tester.pumpAndSettle();
      expect(tester.hasRunningAnimations, isFalse);
    });

    testWidgets('3-7 AC-3 product card skeleton shimmers with motion on', (
      tester,
    ) async {
      await pumpState(
        tester,
        const SizedBox(width: 180, height: 320, child: ProductCardSkeleton()),
      );
      expect(find.byType(SkeletonBlock), findsWidgets);
      expect(tester.hasRunningAnimations, isTrue);
    });

    for (final still in [false, true]) {
      testWidgets('3-7 AC-3 product card skeleton bars are visible '
          '(reduce motion: $still)', (tester) async {
        await pumpState(
          tester,
          const SizedBox(width: 180, height: 320, child: ProductCardSkeleton()),
          media: (m) => m.copyWith(disableAnimations: still),
        );
        final blocks = find.byType(SkeletonBlock);
        expect(blocks, findsNWidgets(3));
        final image = tester.getSize(blocks.at(0));
        final title = tester.getSize(blocks.at(1));
        final subtitle = tester.getSize(blocks.at(2));
        expect(image.width, 180);
        expect(title.height, 14);
        expect(title.width, greaterThan(100));
        expect(subtitle.width, greaterThan(0));
        expect(subtitle.width, lessThan(title.width));
      });
    }
  });

  group('3-7 AC-2 listing errors are inline with Retry', () {
    testWidgets('3-7 AC-2 a 5xx on the first listing page shows backend copy '
        'and Retry recovers', (tester) async {
      final l10n = lookupAppLocalizations(const Locale('en'));
      var failing = true;
      final adapter = FakeApiAdapter((r) {
        if (r.path == '/products' && failing) {
          return (status: 503, body: {'code': 'unavailable'});
        }
        return defaultHandler(r);
      });
      await pumpBrowseApp(tester, size: tallPhone, adapter: adapter);
      await tester.tap(find.text('Category 2'));
      await tester.pumpAndSettle();

      expect(find.byType(ListingScreen), findsOneWidget);
      expect(find.text(l10n.errorBackend), findsOneWidget);
      expect(find.text(l10n.retry), findsOneWidget);
      expect(find.textContaining('503'), findsNothing);
      expect(find.byType(Dialog), findsNothing);
      expect(find.byType(ProductCardSkeleton), findsNothing);

      failing = false;
      await tester.tap(find.text(l10n.retry));
      await tester.pumpAndSettle();
      expect(find.text(l10n.errorBackend), findsNothing);
      expect(find.byType(ProductCard), findsWidgets);
    });

    testWidgets('3-7 AC-2 a failed next page keeps loaded cards and shows '
        'offline copy with Retry below them', (tester) async {
      final l10n = lookupAppLocalizations(const Locale('en'));
      var failing = true;
      final adapter = FakeApiAdapter((r) {
        if (r.path == '/products' &&
            r.queryParameters['cursor'] != null &&
            failing) {
          throw DioException.connectionError(requestOptions: r, reason: 'x');
        }
        return defaultHandler(r);
      });
      final container = await pumpBrowseApp(
        tester,
        size: tallPhone,
        adapter: adapter,
      );
      await tester.tap(find.text('Category 2'));
      await tester.pumpAndSettle();

      expect(find.byType(ProductCard), findsNWidgets(3));
      expect(find.text(l10n.errorOffline), findsOneWidget);
      expect(find.text(l10n.retry), findsOneWidget);
      expect(find.byType(Dialog), findsNothing);

      failing = false;
      await tester.tap(find.text(l10n.retry));
      await tester.pumpAndSettle();
      expect(find.text(l10n.errorOffline), findsNothing);
      expect(find.byType(ProductCard), findsNWidgets(4));
      expect(find.text(l10n.listingEnd), findsOneWidget);
      // An offline failure starts the 3-6 probe; stop its timer (T-5).
      container.read(connectivityProvider.notifier).reportOnline();
    });
  });
}
