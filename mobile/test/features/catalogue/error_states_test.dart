// FR-42.AC-2 / AC-3 on real screens: a catalogue load that fails offline
// shows the no-internet copy and Retry inline, never a dialog.
import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/l10n/app_localizations.dart';
import 'package:simian/core/router/app_router.dart';
import 'package:simian/features/catalogue/ui/home_screen.dart';

import '../browse_fakes.dart';

void main() {
  for (final locale in const [Locale('en'), Locale('es')]) {
    testWidgets(
      'FR-42.AC-2 offline home shows no-internet copy and Retry inline '
      '(${locale.languageCode})',
      (tester) async {
        final l10n = lookupAppLocalizations(locale);
        var offline = true;
        final adapter = FakeApiAdapter((r) {
          if (r.path == '/categories' && offline) {
            throw DioException.connectionError(
              requestOptions: r,
              reason: 'no route to host',
            );
          }
          return defaultHandler(r);
        });
        await pumpBrowseApp(
          size: tallPhone,
          tester,
          adapter: adapter,
          locale: locale,
        );
        expect(find.text(l10n.errorOffline), findsOneWidget);
        expect(find.text(l10n.retry), findsOneWidget);
        expect(find.textContaining('no route'), findsNothing);
        expect(find.byType(Dialog), findsNothing);

        offline = false;
        await tester.tap(find.text(l10n.retry));
        await tester.pumpAndSettle();
        expect(find.byType(CategoryTile), findsNWidgets(8));
      },
    );
  }

  testWidgets('FR-42.AC-2 a missing product offers Retry and Go to Home', (
    tester,
  ) async {
    final adapter = FakeApiAdapter((r) {
      if (r.path.startsWith('/products/')) {
        return (status: 404, body: {'code': 'not_found'});
      }
      return defaultHandler(r);
    });
    final container = await pumpBrowseApp(
      size: tallPhone,
      tester,
      adapter: adapter,
    );
    container.read(routerProvider).push('/shop/product/missing');
    await tester.pumpAndSettle();
    final l10n = lookupAppLocalizations(const Locale('en'));
    expect(find.text(l10n.errorNotFound), findsOneWidget);
    expect(find.text(l10n.retry), findsOneWidget);
    await tester.tap(find.text(l10n.goHome));
    await tester.pumpAndSettle();
    expect(find.byType(HomeScreen), findsOneWidget);
    expect(find.byType(CategoryTile), findsNWidgets(8));
  });
}
