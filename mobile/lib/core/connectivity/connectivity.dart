import 'dart:async';
import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../api/simian_client.dart';

/// Whether the backend was reachable at the last request (FR-41).
enum NetworkStatus { online, offline }

/// `true` when [e] means no response arrived (no signal, DNS, timeout),
/// as opposed to an HTTP error response from a reachable backend.
bool isTransportFailure(DioException e) => switch (e.type) {
  DioExceptionType.connectionTimeout ||
  DioExceptionType.sendTimeout ||
  DioExceptionType.receiveTimeout ||
  DioExceptionType.connectionError => true,
  DioExceptionType.unknown => e.response == null && e.error is IOException,
  DioExceptionType.badResponse ||
  DioExceptionType.transformTimeout ||
  DioExceptionType.badCertificate ||
  DioExceptionType.cancel => false,
};

/// The network status inferred from request outcomes. While offline it
/// calls [probe] every [probeInterval]; the probe's own outcome (through the
/// interceptor) brings the status back online.
class ConnectivityNotifier extends StateNotifier<NetworkStatus> {
  ConnectivityNotifier({required this.probe, required this.probeInterval})
    : super(NetworkStatus.online);

  final Future<void> Function() probe;
  final Duration probeInterval;
  Timer? _timer;
  bool _probing = false;

  void reportOnline() {
    _timer?.cancel();
    _timer = null;
    if (mounted) state = NetworkStatus.online;
  }

  void reportOffline() {
    if (!mounted) return;
    state = NetworkStatus.offline;
    _timer ??= Timer.periodic(probeInterval, (_) async {
      // A slow probe is not overlapped by the next tick.
      if (_probing) return;
      _probing = true;
      try {
        await probe();
      } finally {
        _probing = false;
      }
    });
  }

  @override
  void dispose() {
    _timer?.cancel();
    super.dispose();
  }
}

/// Feeds a [ConnectivityNotifier]: any HTTP response means online, a
/// transport failure means offline.
class ConnectivityInterceptor extends Interceptor {
  ConnectivityInterceptor(this._notifier);

  final ConnectivityNotifier _notifier;

  @override
  void onResponse(Response response, ResponseInterceptorHandler handler) {
    _notifier.reportOnline();
    handler.next(response);
  }

  @override
  void onError(DioException err, ErrorInterceptorHandler handler) {
    if (err.response != null) {
      _notifier.reportOnline();
    } else if (isTransportFailure(err)) {
      _notifier.reportOffline();
    }
    handler.next(err);
  }
}

/// How often the backend is probed while offline. Tests override it (T-5).
final connectivityProbeIntervalProvider = Provider<Duration>(
  (ref) => const Duration(seconds: 15),
);

/// The current [NetworkStatus]; probes `GET /healthz` while offline.
final connectivityProvider =
    StateNotifierProvider<ConnectivityNotifier, NetworkStatus>((ref) {
      return ConnectivityNotifier(
        probe: () async {
          try {
            await ref.read(dioProvider).get<void>('/healthz');
          } catch (_) {
            // The interceptor already recorded the outcome.
          }
        },
        probeInterval: ref.watch(connectivityProbeIntervalProvider),
      );
    });
