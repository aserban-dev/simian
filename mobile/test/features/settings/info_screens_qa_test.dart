import 'dart:convert';
import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/features/settings/domain/info_links.dart';

import '../browse_fakes.dart';

// QA coverage for story 10-3 beyond info_screens_test.dart: guest access
// without any credential or account prompt, the Spanish copy, and the tip
// wording rule (FR-52, FR-53, FR-17.AC-10).

FakeResponse _handler(RequestOptions r) => r.path == '/credits'
    ? (
        status: 200,
        body: {
          'sources': [
            {'source': 'Wikimedia Commons', 'license': 'CC BY 4.0'},
          ],
          'items': [
            {
              'source': 'Wikimedia Commons',
              'license': 'CC BY 4.0',
              'creator_name': null,
              'source_url': 'https://example.test/1',
            },
          ],
          'next_cursor': null,
        },
      )
    : defaultHandler(r);

Future<(FakeApiAdapter, List<Uri>)> _pump(
  WidgetTester tester, {
  Locale locale = const Locale('en'),
  String profileTab = 'Profile',
}) async {
  final adapter = FakeApiAdapter(_handler);
  final launched = <Uri>[];
  await pumpBrowseApp(
    tester,
    adapter: adapter,
    locale: locale,
    extra: [
      externalLinkLauncherProvider.overrideWithValue((uri) async {
        launched.add(uri);
        return true;
      }),
      appVersionProvider.overrideWith((ref) async => '1.2.3'),
    ],
  );
  await tester.tap(find.text(profileTab));
  await tester.pumpAndSettle();
  return (adapter, launched);
}

const _accountPrompts = ['Sign in', 'Log in', 'Create account', 'Iniciar'];

void _expectNoAccountPrompt() {
  for (final p in _accountPrompts) {
    expect(find.textContaining(p), findsNothing, reason: p);
  }
}

void main() {
  testWidgets(
    'AC-1 AC-2 AC-3 guest opens every info screen with no account prompt '
    'and only an anonymous GET /credits',
    (tester) async {
      final (adapter, launched) = await _pump(tester);
      final before = adapter.requests.length;
      _expectNoAccountPrompt();

      await tester.tap(find.text('Photo credits'));
      await tester.pumpAndSettle();
      _expectNoAccountPrompt();
      await tester.pageBack();
      await tester.pumpAndSettle();

      await tester.tap(find.text('Privacy policy'));
      await tester.pump();
      await tester.tap(find.text('About'));
      await tester.pumpAndSettle();
      _expectNoAccountPrompt();

      final made = adapter.requests.sublist(before);
      expect(made.map((r) => r.path), ['/credits']);
      expect(made.single.method, 'GET');
      final headers = made.single.headers.keys.map((k) => k.toLowerCase());
      expect(headers, isNot(contains('authorization')));
      expect(launched, [privacyPolicyUrl]);
    },
  );

  test('AC-2 privacy policy URL is https on the store-listed path', () {
    expect(privacyPolicyUrl.scheme, 'https');
    expect(privacyPolicyUrl.path, '/privacy.html');
  });

  testWidgets('AC-1 Spanish credits show licence and unknown creator copy', (
    tester,
  ) async {
    await _pump(tester, locale: const Locale('es'), profileTab: 'Perfil');
    await tester.tap(find.text('Créditos de las fotos'));
    await tester.pumpAndSettle();
    expect(find.text('Licencia: CC BY 4.0'), findsOneWidget);
    expect(find.text('Autor desconocido'), findsOneWidget);
    expect(find.text('Cargar más'), findsNothing);
  });

  testWidgets('AC-2 AC-3 Spanish privacy and About copy', (tester) async {
    final (_, launched) = await _pump(
      tester,
      locale: const Locale('es'),
      profileTab: 'Perfil',
    );
    await tester.tap(find.text('Política de privacidad'));
    await tester.pump();
    expect(launched, [privacyPolicyUrl]);

    await tester.tap(find.text('Acerca de'));
    await tester.pumpAndSettle();
    expect(find.text('Simian'), findsOneWidget);
    expect(find.text('Versión 1.2.3'), findsOneWidget);
    expect(find.textContaining('de mentira'), findsOneWidget);
    expect(find.textContaining('pagos reales'), findsOneWidget);
    expect(find.text('Apoya a Simian'), findsOneWidget);
    expect(find.text(supportEmail), findsOneWidget);
  });

  test('AC-3 About and tip copy never says donation (FR-17.AC-10)', () {
    for (final lang in ['en', 'es']) {
      final arb =
          jsonDecode(File('lib/core/l10n/app_$lang.arb').readAsStringSync())
              as Map<String, Object?>;
      arb.forEach((key, value) {
        if (key.startsWith('@') || value is! String) return;
        if (!key.startsWith('about')) return;
        expect(
          value.toLowerCase(),
          isNot(matches(RegExp('donat|donaci|donativo|donar'))),
          reason: '$lang:$key',
        );
      });
    }
  });
}
