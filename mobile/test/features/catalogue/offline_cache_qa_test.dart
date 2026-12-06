import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/connectivity/connectivity.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/cache_then_network.dart';

import '../browse_fakes.dart';

/// QA coverage for story 3-6 (offline cache and banner) beyond the
/// developer's tests: cached listings, the offline/HTTP-error split, Spanish
/// copy, banner layout and the probe lifecycle (T-1, T-3, T-5).

Never _offline(RequestOptions r) => throw DioException(
  requestOptions: r,
  type: DioExceptionType.connectionError,
);

const _bannerKey = Key('offline-banner');

/// Cancels the offline probe timer, which would otherwise outlive the test.
void _stopProbes(ProviderContainer container) =>
    container.read(connectivityProvider.notifier).reportOnline();

/// A store holding the categories and the first `c2` listing page, both
/// fetched [age] before [fixedNow], with names prefixed by `Old `.
Future<AppDatabase> _seeded({Duration age = const Duration(hours: 1)}) async {
  final db = memoryDatabase();
  addTearDown(db.close);
  final store = CacheStore(db);
  final categories = categoriesJson();
  for (final c in categories['items']! as List) {
    final m = c as Map<String, Object?>;
    m['name'] = 'Old ${m['name']}';
  }
  final at = fixedNow.subtract(age);
  await store.put('categories:en', jsonEncode(categories), at);
  final page = productPage(null).body! as Map<String, Object?>;
  for (final p in page['items']! as List) {
    final m = p as Map<String, Object?>;
    m['name'] = 'Old ${m['name']}';
  }
  await store.put('products:c2:en:', jsonEncode(page), at);
  return db;
}

void main() {
  testWidgets('AC-1 a cached listing page shows with no signal and is not '
      'fetched again', (tester) async {
    final db = await _seeded();
    final adapter = FakeApiAdapter(_offline);
    final container = await pumpBrowseApp(tester, adapter: adapter, db: db);
    await tester.tap(find.text('Old Category 2'));
    await tester.pumpAndSettle();
    expect(find.text('Old Product p1'), findsOneWidget);
    final firstPageFetches = adapter.requests.where(
      (r) => r.path == '/products' && r.queryParameters['cursor'] == null,
    );
    expect(firstPageFetches, isEmpty);
    _stopProbes(container);
  });

  testWidgets('AC-2 pull to refresh with no signal keeps the cached data '
      'and shows the banner', (tester) async {
    final db = await _seeded();
    final adapter = FakeApiAdapter(_offline);
    final container = await pumpBrowseApp(tester, adapter: adapter, db: db);
    expect(adapter.requests, isEmpty);
    expect(find.byKey(_bannerKey), findsNothing);
    await tester.fling(find.text('Old Category 1'), const Offset(0, 400), 1000);
    await tester.pumpAndSettle();
    expect(adapter.requests.map((r) => r.path), contains('/categories'));
    expect(find.text('Old Category 1'), findsOneWidget);
    expect(find.byKey(_bannerKey), findsOneWidget);
    expect(find.text('Retry'), findsNothing);
    _stopProbes(container);
  });

  testWidgets('AC-3 an HTTP error from a reachable backend shows no banner '
      'and the generic message, not the needs-connection one', (tester) async {
    final adapter = FakeApiAdapter(
      (_) => (status: 500, body: {'code': 'internal'}),
    );
    await pumpBrowseApp(tester, adapter: adapter);
    expect(find.byKey(_bannerKey), findsNothing);
    expect(
      find.text('Something went wrong. Check your connection and try again.'),
      findsOneWidget,
    );
    expect(
      find.text('This needs a connection. Check your signal and try again.'),
      findsNothing,
    );
  });

  testWidgets('AC-3 the banner and the needs-connection message are in '
      'Spanish for es', (tester) async {
    final container = await pumpBrowseApp(
      tester,
      adapter: FakeApiAdapter(_offline),
      locale: const Locale('es'),
    );
    expect(
      find.text('Estás sin conexión. Te mostramos lo que guardamos antes.'),
      findsOneWidget,
    );
    expect(
      find.text(
        'Esto necesita conexión. Comprueba tu señal e inténtalo de nuevo.',
      ),
      findsOneWidget,
    );
    _stopProbes(container);
  });

  testWidgets('AC-3 the banner sits above the content and never covers it', (
    tester,
  ) async {
    final db = await _seeded(age: const Duration(days: 2));
    final container = await pumpBrowseApp(
      tester,
      adapter: FakeApiAdapter(_offline),
      db: db,
    );
    final banner = tester.getRect(find.byKey(_bannerKey));
    final tile = tester.getRect(find.text('Old Category 1'));
    expect(banner.top, 0);
    expect(tile.top, greaterThanOrEqualTo(banner.bottom));
    _stopProbes(container);
  });

  group('AC-3 ConnectivityNotifier probes', () {
    const interval = Duration(seconds: 5);

    testWidgets('AC-3 probes run only while offline and stop once online', (
      tester,
    ) async {
      var probes = 0;
      final notifier = ConnectivityNotifier(
        probe: () async => probes++,
        probeInterval: interval,
      );
      addTearDown(notifier.dispose);
      await tester.pump(interval * 2);
      expect(probes, 0, reason: 'no probe while online');
      notifier.reportOffline();
      expect(notifier.state, NetworkStatus.offline);
      await tester.pump(interval);
      expect(probes, 1);
      notifier.reportOffline();
      await tester.pump(interval);
      expect(probes, 2, reason: 'a second offline report adds no timer');
      notifier.reportOnline();
      expect(notifier.state, NetworkStatus.online);
      await tester.pump(interval * 3);
      expect(probes, 2);
    });

    testWidgets('AC-3 a slow probe is not overlapped by the next tick', (
      tester,
    ) async {
      var probes = 0;
      final pending = Completer<void>();
      final notifier = ConnectivityNotifier(
        probe: () {
          probes++;
          return pending.future;
        },
        probeInterval: interval,
      );
      addTearDown(notifier.dispose);
      notifier.reportOffline();
      await tester.pump(interval * 3);
      expect(probes, 1);
      pending.complete();
      await tester.pump(interval);
      expect(probes, 2);
      notifier.reportOnline();
    });
  });
}
