import 'dart:convert';
import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/features/settings/ui/credits_screen.dart';
import 'package:simian/features/settings/domain/info_links.dart';

import '../browse_fakes.dart';

Map<String, Object?> creditItem(String n, {String? creator}) => {
  'source': 'Wikimedia Commons',
  'license': 'CC BY 4.0',
  'creator_name': creator,
  'source_url': 'https://example.test/$n',
};

FakeResponse creditsHandler(RequestOptions r) {
  if (r.path != '/credits') return defaultHandler(r);
  final cursor = r.queryParameters['cursor'] as String?;
  return cursor == null
      ? (
          status: 200,
          body: {
            'sources': [
              {'source': 'Wikimedia Commons', 'license': 'CC BY 4.0'},
            ],
            'items': [creditItem('1', creator: 'Ada'), creditItem('2')],
            'next_cursor': 'n2',
          },
        )
      : (
          status: 200,
          body: {
            'sources': [
              {'source': 'Wikimedia Commons', 'license': 'CC BY 4.0'},
            ],
            'items': [creditItem('3', creator: 'Bo')],
            'next_cursor': null,
          },
        );
}

Future<(FakeApiAdapter, List<Uri>)> pump(
  WidgetTester tester, {
  FakeResponse Function(RequestOptions)? handler,
  bool launchOk = true,
}) async {
  final adapter = FakeApiAdapter(handler ?? creditsHandler);
  final launched = <Uri>[];
  await pumpBrowseApp(
    tester,
    adapter: adapter,
    extra: [
      externalLinkLauncherProvider.overrideWithValue((uri) async {
        launched.add(uri);
        return launchOk;
      }),
      appVersionProvider.overrideWith((ref) async => '1.2.3'),
    ],
  );
  await tester.tap(find.text('Profile'));
  await tester.pumpAndSettle();
  return (adapter, launched);
}

void main() {
  testWidgets('AC-1 guest sees sources, creators, unknown creator, paging', (
    tester,
  ) async {
    final (adapter, launched) = await pump(tester);
    await tester.tap(find.text('Photo credits'));
    await tester.pumpAndSettle();
    expect(find.text('Licence: CC BY 4.0'), findsOneWidget);
    expect(find.text('Ada'), findsOneWidget);
    expect(find.text('Unknown creator'), findsOneWidget);
    expect(find.text('Load more'), findsOneWidget);

    await tester.tap(find.text('Ada'));
    await tester.pump();
    expect(launched, [Uri.parse('https://example.test/1')]);

    await tester.tap(find.text('Load more'));
    await tester.pumpAndSettle();
    expect(adapter.requests.last.queryParameters['cursor'], 'n2');
    expect(find.text('Bo'), findsOneWidget);
    expect(find.text('Ada'), findsOneWidget);
    expect(find.text('Load more'), findsNothing);
    expect(find.text('Licence: CC BY 4.0'), findsOneWidget);
  });

  testWidgets('AC-1 a double tap on Load more fetches the next page once', (
    tester,
  ) async {
    final (adapter, _) = await pump(tester);
    await tester.tap(find.text('Photo credits'));
    await tester.pumpAndSettle();

    // Both taps land on the same frame, before the spinner replaces the
    // button, so only the in-flight guard stops the second fetch.
    await tester.tap(find.text('Load more'));
    await tester.tap(find.text('Load more'));
    await tester.pumpAndSettle();

    final pageTwo = adapter.requests.where(
      (r) => r.path == '/credits' && r.queryParameters['cursor'] == 'n2',
    );
    expect(pageTwo, hasLength(1));
    expect(find.text('Bo'), findsOneWidget);
    expect(find.text('Ada'), findsOneWidget);
  });

  test('AC-1 only well-formed http(s) source links are opened', () {
    expect(
      webLink('https://example.test/1'),
      Uri.parse('https://example.test/1'),
    );
    expect(webLink('javascript:alert(1)'), isNull);
    expect(webLink('file:///etc/hosts'), isNull);
    expect(webLink('https://'), isNull);
    expect(webLink('http://[bad'), isNull);
  });

  testWidgets('AC-1 load failure shows ErrorPanel and Retry refetches', (
    tester,
  ) async {
    var fail = true;
    final (_, _) = await pump(
      tester,
      handler: (r) => r.path == '/credits' && fail
          ? (status: 503, body: {'code': 'unavailable'})
          : creditsHandler(r),
    );
    await tester.tap(find.text('Photo credits'));
    await tester.pumpAndSettle();
    expect(find.text('Retry'), findsOneWidget);
    fail = false;
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(find.text('Ada'), findsOneWidget);
  });

  testWidgets('AC-1 a failed launch shows the snackbar', (tester) async {
    await pump(tester, launchOk: false);
    await tester.tap(find.text('Photo credits'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Ada'));
    await tester.pump();
    expect(find.text("Couldn't open the link"), findsOneWidget);
  });

  testWidgets('AC-2 privacy policy launches the store-listed URL', (
    tester,
  ) async {
    final (_, launched) = await pump(tester);
    await tester.tap(find.text('Privacy policy'));
    await tester.pump();
    expect(launched, [Uri.parse('https://simian.example/privacy.html')]);
  });

  testWidgets('AC-2 privacy policy launch failure shows the snackbar', (
    tester,
  ) async {
    await pump(tester, launchOk: false);
    await tester.tap(find.text('Privacy policy'));
    await tester.pump();
    expect(find.text("Couldn't open the link"), findsOneWidget);
  });

  testWidgets('AC-3 About shows name, version, copy, support and contact', (
    tester,
  ) async {
    final (_, launched) = await pump(tester);
    await tester.tap(find.text('About'));
    await tester.pumpAndSettle();
    expect(find.text('Simian'), findsOneWidget);
    expect(find.text('Version 1.2.3'), findsOneWidget);
    expect(find.textContaining('pretend'), findsOneWidget);
    expect(find.textContaining('real payments'), findsOneWidget);
    expect(find.text('Support Simian'), findsOneWidget);
    await tester.tap(find.text('support@simian.example'));
    await tester.pump();
    expect(launched, [Uri.parse('mailto:support@simian.example')]);
  });

  testWidgets('AC-1 a failed next page keeps items and retries the cursor', (
    tester,
  ) async {
    var failNext = true;
    final (adapter, _) = await pump(
      tester,
      handler: (r) =>
          r.path == '/credits' &&
              r.queryParameters['cursor'] == 'n2' &&
              failNext
          ? (status: 503, body: {'code': 'unavailable'})
          : creditsHandler(r),
    );
    await tester.tap(find.text('Photo credits'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Load more'));
    await tester.pumpAndSettle();
    expect(find.text('Ada'), findsOneWidget);
    expect(find.text('Load more'), findsNothing);
    await tester.scrollUntilVisible(find.text('Retry'), 100);
    failNext = false;
    await tester.tap(find.text('Retry'));
    await tester.pumpAndSettle();
    expect(adapter.requests.last.queryParameters['cursor'], 'n2');
    expect(find.text('Bo'), findsOneWidget);
    expect(find.text('Ada'), findsOneWidget);
  });

  testWidgets('AC-1 a non-http source link is never launched', (tester) async {
    final handle = tester.ensureSemantics();
    final (_, launched) = await pump(
      tester,
      handler: (r) => r.path == '/credits'
          ? (
              status: 200,
              body: {
                'sources': [
                  {'source': 'Wikimedia Commons', 'license': 'CC BY 4.0'},
                ],
                'items': [
                  {
                    ...creditItem('1', creator: 'Eve'),
                    'source_url': 'javascript:alert(1)',
                  },
                  creditItem('2', creator: '   '),
                ],
                'next_cursor': null,
              },
            )
          : defaultHandler(r),
    );
    await tester.tap(find.text('Photo credits'));
    await tester.pumpAndSettle();
    // The row is plain text: no button role, hint, tap action or icon.
    expect(
      tester.getSemantics(
        find.bySemanticsLabel('Eve, Wikimedia Commons, licence CC BY 4.0'),
      ),
      matchesSemantics(label: 'Eve, Wikimedia Commons, licence CC BY 4.0'),
    );
    expect(find.byIcon(Icons.open_in_new), findsOneWidget);
    await tester.tap(find.text('Eve'));
    await tester.pump();
    expect(launched, isEmpty);
    // C-7: a blank creator name falls back to the unknown-creator copy.
    expect(find.text('Unknown creator'), findsOneWidget);
    handle.dispose();
  });

  testWidgets('C-M4 tappable rows carry screen-reader labels and hints', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    await pump(tester);
    expect(
      tester.getSemantics(find.bySemanticsLabel('Privacy policy')),
      matchesSemantics(
        label: 'Privacy policy',
        hint: 'Opens in your browser',
        isButton: true,
        hasTapAction: true,
      ),
    );
    await tester.tap(find.text('Photo credits'));
    await tester.pumpAndSettle();
    expect(
      tester.getSemantics(
        find.bySemanticsLabel('Ada, Wikimedia Commons, licence CC BY 4.0'),
      ),
      matchesSemantics(
        label: 'Ada, Wikimedia Commons, licence CC BY 4.0',
        hint: 'Opens in your browser',
        isButton: true,
        hasTapAction: true,
      ),
    );
    handle.dispose();
  });

  test('AC-2 links match the store listings', () {
    for (final lang in ['en', 'es']) {
      final listing = File('../store/listings/$lang.json').readAsStringSync();
      final values = <String, Object?>{};
      void collect(Object? node) {
        if (node is Map) {
          node.forEach((k, v) {
            values[k as String] = v;
            collect(v);
          });
        } else if (node is List) {
          node.forEach(collect);
        }
      }

      collect(jsonDecode(listing));
      expect(values['privacy_policy_url'], privacyPolicyUrl.toString());
      expect(values['support_email'], supportEmail);
    }
  });
}
