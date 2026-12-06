import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/connectivity/connectivity.dart';

import '../../features/browse_fakes.dart';

/// A transport failure, as dio reports one with no signal.
Never offline(RequestOptions r) => throw DioException(
  requestOptions: r,
  type: DioExceptionType.connectionError,
);

void main() {
  group('AC-3 isTransportFailure', () {
    final r = RequestOptions(path: '/x');
    test('AC-3 no response is a transport failure', () {
      for (final type in [
        DioExceptionType.connectionError,
        DioExceptionType.connectionTimeout,
        DioExceptionType.sendTimeout,
        DioExceptionType.receiveTimeout,
      ]) {
        expect(
          isTransportFailure(DioException(requestOptions: r, type: type)),
          isTrue,
        );
      }
      expect(
        isTransportFailure(
          DioException(requestOptions: r, error: const SocketException('down')),
        ),
        isTrue,
      );
    });

    test('AC-3 an HTTP error response is not a transport failure', () {
      expect(
        isTransportFailure(
          DioException(
            requestOptions: r,
            type: DioExceptionType.badResponse,
            response: Response(requestOptions: r, statusCode: 500),
          ),
        ),
        isFalse,
      );
      expect(
        isTransportFailure(
          DioException(requestOptions: r, type: DioExceptionType.cancel),
        ),
        isFalse,
      );
    });
  });

  group('AC-3 ConnectivityInterceptor', () {
    test('AC-3 transport failure is offline, any response is online', () async {
      final notifier = ConnectivityNotifier(
        probe: () async {},
        probeInterval: const Duration(days: 1),
      );
      addTearDown(notifier.dispose);
      var fail = true;
      final dio = Dio(BaseOptions(baseUrl: 'https://api.test'))
        ..httpClientAdapter = FakeApiAdapter(
          (r) => fail ? offline(r) : (status: 503, body: {'code': 'x'}),
        )
        ..interceptors.add(ConnectivityInterceptor(notifier));
      await expectLater(dio.get<void>('/x'), throwsA(isA<DioException>()));
      expect(notifier.state, NetworkStatus.offline);
      fail = false;
      await expectLater(dio.get<void>('/x'), throwsA(isA<DioException>()));
      expect(notifier.state, NetworkStatus.online);
    });
  });

  group('AC-3 offline banner', () {
    const interval = Duration(seconds: 5);

    testWidgets('AC-3 a transport failure shows the banner on every tab; '
        'a probe response hides it', (tester) async {
      var down = true;
      final adapter = FakeApiAdapter(
        (r) => down ? offline(r) : defaultHandler(r),
      );
      await pumpBrowseApp(
        tester,
        adapter: adapter,
        extra: [connectivityProbeIntervalProvider.overrideWithValue(interval)],
      );
      final banner = find.byKey(const Key('offline-banner'));
      expect(banner, findsOneWidget);
      expect(
        find.text("You're offline. Showing what we saved earlier."),
        findsOneWidget,
      );
      // AC-3 a no-cache load that fails offline says there is no connection
      // (story 3-7's offline copy).
      expect(
        find.text("You're offline. Check your connection and try again."),
        findsOneWidget,
      );
      for (final tab in ['Basket', 'Orders', 'Profile', 'Shop']) {
        await tester.tap(find.text(tab).last);
        await tester.pumpAndSettle();
        expect(banner, findsOneWidget, reason: tab);
      }

      final before = adapter.requests.length;
      await tester.pump(interval);
      await tester.pumpAndSettle();
      expect(adapter.requests.length, before + 1);
      expect(adapter.requests.last.path, '/healthz');
      expect(banner, findsOneWidget);

      down = false;
      await tester.pump(interval);
      await tester.pumpAndSettle();
      expect(banner, findsNothing);
    });
  });
}
