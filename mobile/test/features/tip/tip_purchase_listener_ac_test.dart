// Story 10-4 QA expansion (T-1): cases the developer tests do not cover.
// AC-1 launch wiring and kill switch, AC-2 ordering and exactly-once across
// batches, AC-3 single source of the ids, AC-4 no API, HTTP or storage.
// No store, network or clock (T-3, T-5): the store stream is a controller
// and every async step is driven by a Completer.
import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:in_app_purchase/in_app_purchase.dart';
import 'package:simian/core/integrations/integration_gate.dart';
import 'package:simian/features/tip/data/tip_purchase_listener.dart';

PurchaseDetails _p(
  String? id,
  PurchaseStatus status, {
  String product = 'simian.tip.3',
}) {
  final d = PurchaseDetails(
    purchaseID: id,
    productID: product,
    verificationData: PurchaseVerificationData(
      localVerificationData: '',
      serverVerificationData: '',
      source: 'test',
    ),
    transactionDate: '1',
    status: status,
  );
  d.pendingCompletePurchase = true;
  return d;
}

Future<void> _drain() async {
  for (var i = 0; i < 4; i++) {
    await Future<void>.delayed(Duration.zero);
  }
}

IntegrationGate _gate({required bool open}) => IntegrationGate(
  {'tips.enabled': open},
  approved: {'app_store_billing', 'google_play_billing'},
  adapterRows: {
    'tips_apple': ['app_store_billing'],
    'tips_google': ['google_play_billing'],
  },
  keyAdapters: {
    'tips.enabled': ['tips_apple', 'tips_google'],
  },
);

Iterable<File> _dartFiles(String dir) => Directory(dir)
    .listSync(recursive: true)
    .whereType<File>()
    .where((f) => f.path.endsWith('.dart'));

/// Imports a tip file must never have: the API client, any HTTP client,
/// Drift or the app store, or a key-value/file store (FR-51).
final _forbiddenImport = RegExp(
  r'''import\s+['"][^'"]*(simian_api|core/api|package:dio|package:http/|drift|core/store|shared_preferences|flutter_secure_storage|path_provider|dart:io)''',
);

void main() {
  group('AC-2 exactly once', () {
    test('AC-2 a tip completed while the app was killed arrives as restored '
        'and is finished then thanked once', () async {
      final store = StreamController<List<PurchaseDetails>>();
      final finished = <String>[];
      final outcomes = <TipOutcome>[];
      final l = TipPurchaseListener(store.stream, (p) async {
        finished.add(p.purchaseID!);
      })..start();
      l.outcomes.listen(outcomes.add);

      store.add([_p('K1', PurchaseStatus.restored, product: 'simian.tip.10')]);
      await _drain();

      expect(finished, ['K1']);
      expect(outcomes.single, isA<TipThanked>());
      expect((outcomes.single as TipThanked).productId, 'simian.tip.10');
    });

    test('AC-2 thank-you is emitted only after finish completes', () async {
      final store = StreamController<List<PurchaseDetails>>();
      final gate = Completer<void>();
      final outcomes = <TipOutcome>[];
      final l = TipPurchaseListener(store.stream, (_) => gate.future)..start();
      l.outcomes.listen(outcomes.add);

      store.add([_p('O1', PurchaseStatus.purchased)]);
      await _drain();
      expect(outcomes, isEmpty, reason: 'not thanked before finish');

      gate.complete();
      await _drain();
      expect(outcomes.single, isA<TipThanked>());
    });

    test('AC-2 redelivery while finish is in flight is not finished or '
        'thanked twice', () async {
      final store = StreamController<List<PurchaseDetails>>();
      final gate = Completer<void>();
      var calls = 0;
      final outcomes = <TipOutcome>[];
      final l = TipPurchaseListener(store.stream, (_) {
        calls++;
        return gate.future;
      })..start();
      l.outcomes.listen(outcomes.add);

      store.add([_p('F1', PurchaseStatus.purchased)]);
      await _drain();
      store.add([_p('F1', PurchaseStatus.restored)]);
      await _drain();
      gate.complete();
      await _drain();
      store.add([_p('F1', PurchaseStatus.purchased)]);
      await _drain();

      expect(calls, 1);
      expect(outcomes.whereType<TipThanked>(), hasLength(1));
    });

    test('AC-2 a failed finish is retried and thanked once when it '
        'succeeds', () async {
      final store = StreamController<List<PurchaseDetails>>();
      var fail = true;
      var calls = 0;
      final outcomes = <TipOutcome>[];
      final l = TipPurchaseListener(store.stream, (_) async {
        calls++;
        if (fail) throw StateError('consume failed');
      })..start();
      l.outcomes.listen(outcomes.add);

      store.add([_p('R1', PurchaseStatus.purchased)]);
      await _drain();
      expect(outcomes, isEmpty);

      fail = false;
      store.add([_p('R1', PurchaseStatus.restored)]);
      await _drain();
      store.add([_p('R1', PurchaseStatus.restored)]);
      await _drain();

      expect(calls, 2);
      expect(outcomes.whereType<TipThanked>(), hasLength(1));
    });

    test('AC-2 Ask to Buy: pending is never finished or thanked; approval '
        'later thanks once', () async {
      final store = StreamController<List<PurchaseDetails>>();
      final finished = <String>[];
      final outcomes = <TipOutcome>[];
      final l = TipPurchaseListener(store.stream, (p) async {
        finished.add(p.purchaseID!);
      })..start();
      l.outcomes.listen(outcomes.add);

      store.add([_p('A1', PurchaseStatus.pending)]);
      store.add([_p('A1', PurchaseStatus.pending)]);
      await _drain();
      expect(finished, isEmpty);
      expect(outcomes.whereType<TipThanked>(), isEmpty);

      store.add([_p('A1', PurchaseStatus.purchased)]);
      await _drain();
      expect(finished, ['A1']);
      expect(outcomes.whereType<TipThanked>(), hasLength(1));
    });

    test('AC-2 distinct transactions of the same product are each '
        'thanked', () async {
      final store = StreamController<List<PurchaseDetails>>();
      final outcomes = <TipOutcome>[];
      final l = TipPurchaseListener(store.stream, (_) async {})..start();
      l.outcomes.listen(outcomes.add);

      store.add([
        _p('D1', PurchaseStatus.purchased),
        _p('D2', PurchaseStatus.purchased),
      ]);
      await _drain();
      expect(outcomes.whereType<TipThanked>(), hasLength(2));
    });

    test('AC-2 a store stream error does not stop the listener', () async {
      final store = StreamController<List<PurchaseDetails>>();
      final outcomes = <TipOutcome>[];
      final l = TipPurchaseListener(store.stream, (_) async {})..start();
      l.outcomes.listen(outcomes.add);

      store.addError(StateError('billing service disconnected'));
      store.add([_p('S1', PurchaseStatus.purchased)]);
      await _drain();
      expect(outcomes.single, isA<TipThanked>());
    });

    test('AC-2 start is idempotent: one subscription to the store', () {
      var subscribed = 0;
      final l = TipPurchaseListener(
        Stream.multi((_) => subscribed++),
        (_) async {},
      );
      l.start();
      l.start();
      expect(subscribed, 1);
      expect(l.started, isTrue);
    });
  });

  group('AC-1 launch wiring', () {
    test('AC-1 iOS with the gate open builds the StoreKit store and '
        'subscribes', () {
      final asked = <TargetPlatform>[];
      var subscribed = 0;
      final c = ProviderContainer(
        overrides: [
          integrationGateProvider.overrideWithValue(_gate(open: true)),
        ],
      );
      addTearDown(c.dispose);
      startTipPurchaseListener(
        c,
        platform: TargetPlatform.iOS,
        storeFor: (t) {
          asked.add(t);
          return (
            purchases: Stream.multi((_) => subscribed++),
            finish: (_) async {},
          );
        },
      );
      expect(asked, [TargetPlatform.iOS]);
      expect(subscribed, 1);
    });

    test('AC-1 iOS stays off when only the Apple billing row is not '
        'approved (fail closed)', () {
      var built = 0;
      final gate = IntegrationGate(
        {'tips.enabled': true},
        approved: {'google_play_billing'},
        adapterRows: {
          'tips_apple': ['app_store_billing'],
          'tips_google': ['google_play_billing'],
        },
        keyAdapters: {
          'tips.enabled': ['tips_apple', 'tips_google'],
        },
      );
      final c = ProviderContainer(
        overrides: [integrationGateProvider.overrideWithValue(gate)],
      );
      addTearDown(c.dispose);
      startTipPurchaseListener(
        c,
        platform: TargetPlatform.iOS,
        storeFor: (_) {
          built++;
          return (purchases: const Stream.empty(), finish: (_) async {});
        },
      );
      expect(built, 0);
      expect(c.read(tipPurchaseListenerProvider), isNull);
    });

    test('AC-1 a platform without a tip store never builds one', () {
      var built = 0;
      final c = ProviderContainer(
        overrides: [
          integrationGateProvider.overrideWithValue(_gate(open: true)),
        ],
      );
      addTearDown(c.dispose);
      for (final t in [TargetPlatform.linux, TargetPlatform.macOS]) {
        startTipPurchaseListener(
          c,
          platform: t,
          storeFor: (_) {
            built++;
            return (purchases: const Stream.empty(), finish: (_) async {});
          },
        );
      }
      expect(built, 0);
    });

    test('AC-1 kill switch cancels the store subscription', () async {
      var cancelled = 0;
      final gate = StateProvider<IntegrationGate>((_) => _gate(open: true));
      final c = ProviderContainer(
        overrides: [integrationGateProvider.overrideWith((r) => r.watch(gate))],
      );
      addTearDown(c.dispose);
      startTipPurchaseListener(
        c,
        platform: TargetPlatform.android,
        storeFor: (_) => (
          purchases: Stream.multi((out) => out.onCancel = () => cancelled++),
          finish: (_) async {},
        ),
      );
      expect(c.read(tipPurchaseListenerProvider), isNotNull);

      c.read(gate.notifier).state = _gate(open: false);
      c.read(integrationGateProvider);
      await _drain();
      expect(cancelled, 1);
      expect(c.read(tipPurchaseListenerProvider), isNull);
    });

    test('AC-1 main() runs the app on the same container the listener '
        'was started with', () {
      final src = File('lib/main.dart').readAsStringSync();
      expect(src, contains('startTipPurchaseListener(container)'));
      expect(
        src,
        contains('UncontrolledProviderScope(container: container'),
        reason: 'a second ProviderScope would hide the running listener',
      );
      final ensure = src.indexOf('WidgetsFlutterBinding.ensureInitialized()');
      expect(ensure, greaterThan(-1));
      expect(ensure, lessThan(src.indexOf('startTipPurchaseListener(')));
    });
  });

  group('AC-3 fixed product ids', () {
    test('AC-3 the ids are written only in tip_products.dart', () {
      final id = RegExp(r'simian\.tip\.\d');
      final holders = _dartFiles('lib')
          .where((f) => id.hasMatch(f.readAsStringSync()))
          .map((f) => f.path.replaceAll(r'\', '/'))
          .toList();
      expect(holders, ['lib/features/tip/data/tip_products.dart']);
    });

    test('AC-3 no flavor build file names a tip product', () {
      final files = [
        File('android/app/build.gradle.kts'),
        ...Directory('ios/Flutter').listSync().whereType<File>(),
        ...Directory('config').listSync().whereType<File>(),
      ];
      for (final f in files.where((f) => f.existsSync())) {
        expect(
          f.readAsStringSync(),
          isNot(contains('simian.tip')),
          reason: f.path,
        );
      }
    });
  });

  group('AC-4 no API call and no storage', () {
    test('AC-4 the lint pattern catches an API client import', () {
      for (final line in [
        "import 'package:simian_api/simian_api.dart';",
        "import '../../../core/api/simian_client.dart';",
        "import 'package:dio/dio.dart';",
        "import 'package:shared_preferences/shared_preferences.dart';",
        "import 'dart:io';",
      ]) {
        expect(_forbiddenImport.hasMatch(line), isTrue, reason: line);
      }
      expect(
        _forbiddenImport.hasMatch(
          "import 'package:in_app_purchase/in_app_purchase.dart';",
        ),
        isFalse,
      );
    });

    test('AC-4 features/tip and the tip store adapters import no API, '
        'HTTP or storage', () {
      final files = [
        ..._dartFiles('lib/features/tip'),
        ..._dartFiles('lib/core/integrations/tips_apple'),
        ..._dartFiles('lib/core/integrations/tips_google'),
      ];
      expect(files.length, greaterThanOrEqualTo(4));
      for (final f in files) {
        expect(
          _forbiddenImport.hasMatch(f.readAsStringSync()),
          isFalse,
          reason: f.path,
        );
      }
    });
  });
}
