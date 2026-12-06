// Story 10-4 (FR-51): AC-1 gate and launch order, AC-2 matrix, AC-3 ids,
// AC-4 imports. No store, network or clock (T-3, T-5).
import 'dart:async';
import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:in_app_purchase/in_app_purchase.dart';
import 'package:simian/core/integrations/integration_gate.dart';
import 'package:simian/core/integrations/tips_google/google_tip_store.dart'
    show restoreTimeout;
import 'package:simian/features/tip/data/tip_products.dart';
import 'package:simian/features/tip/data/tip_purchase_listener.dart';

PurchaseDetails _p(
  String? id,
  PurchaseStatus status, {
  String product = 'simian.tip.5',
  bool pendingComplete = true,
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
  d.pendingCompletePurchase = pendingComplete;
  return d;
}

class _Rig {
  _Rig({this.failFor = const {}}) {
    listener = TipPurchaseListener(stream.stream, (p) async {
      finished.add(p.purchaseID ?? '');
      if (failFor.contains(p.purchaseID)) throw StateError('finish');
    })..start();
    listener.outcomes.listen(outcomes.add);
  }
  final Set<String> failFor;
  final stream = StreamController<List<PurchaseDetails>>();
  final finished = <String>[];
  final outcomes = <TipOutcome>[];
  late final TipPurchaseListener listener;

  Future<void> send(List<PurchaseDetails> b) async {
    stream.add(b);
    await Future<void>.delayed(Duration.zero);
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

void main() {
  group('AC-2 listener matrix', () {
    test('purchased: finish then thank once', () async {
      final r = _Rig();
      await r.send([_p('T1', PurchaseStatus.purchased)]);
      expect(r.finished, ['T1']);
      expect(r.outcomes, hasLength(1));
      expect(r.outcomes.single, isA<TipThanked>());
    });

    test('redelivered: no second finish or thank', () async {
      final r = _Rig();
      await r.send([_p('T1', PurchaseStatus.purchased)]);
      await r.send([_p('T1', PurchaseStatus.purchased)]);
      await r.send([
        _p('T1', PurchaseStatus.restored),
        _p('T1', PurchaseStatus.purchased),
      ]);
      expect(r.finished, ['T1']);
      expect(r.outcomes, hasLength(1));
    });

    test('same id twice in one batch: finished and thanked once', () async {
      final r = _Rig();
      await r.send([
        _p('T1', PurchaseStatus.purchased),
        _p('T1', PurchaseStatus.purchased),
      ]);
      expect(r.finished, ['T1']);
      expect(r.outcomes, hasLength(1));
    });

    test('empty ids are not deduped against each other', () async {
      final r = _Rig();
      await r.send([_p('', PurchaseStatus.purchased)]);
      await r.send([_p('', PurchaseStatus.purchased)]);
      expect(r.finished, ['', '']);
      expect(r.outcomes, hasLength(2));
    });

    test('pending then purchased', () async {
      final r = _Rig();
      await r.send([_p('T2', PurchaseStatus.pending)]);
      expect(r.outcomes.single, isA<TipPending>());
      expect(r.finished, isEmpty);
      await r.send([_p('T2', PurchaseStatus.purchased)]);
      expect(r.finished, ['T2']);
      expect(r.outcomes.last, isA<TipThanked>());
    });

    test('finish fails: no thank, retried on redelivery', () async {
      final r = _Rig(failFor: {'T3'});
      await r.send([_p('T3', PurchaseStatus.purchased)]);
      expect(r.outcomes, isEmpty);
      await r.send([_p('T3', PurchaseStatus.purchased)]);
      expect(r.finished, ['T3', 'T3']);
      expect(r.outcomes, isEmpty);
    });

    test('C-8 a finish that never completes times out and the redelivery '
        'is finished and thanked once', () async {
      final stream = StreamController<List<PurchaseDetails>>();
      final calls = <String>[];
      final outcomes = <TipOutcome>[];
      final listener = TipPurchaseListener(stream.stream, (p) {
        calls.add(p.purchaseID!);
        // First call hangs forever; later calls succeed.
        return calls.length == 1 ? Completer<void>().future : Future.value();
      }, finishTimeout: Duration.zero)..start();
      listener.outcomes.listen(outcomes.add);

      stream.add([_p('H1', PurchaseStatus.purchased)]);
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
      expect(outcomes, isEmpty);

      stream.add([_p('H1', PurchaseStatus.purchased)]);
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
      expect(calls, ['H1', 'H1']);
      expect(outcomes.single, isA<TipThanked>());
    });

    test('C-8 a redelivery while the finish is still running is dropped; '
        'the tip is thanked once when the finish completes', () async {
      final stream = StreamController<List<PurchaseDetails>>();
      final gate = Completer<void>();
      var calls = 0;
      final outcomes = <TipOutcome>[];
      final listener = TipPurchaseListener(stream.stream, (_) {
        calls++;
        return gate.future;
      })..start();
      listener.outcomes.listen(outcomes.add);
      addTearDown(listener.dispose);

      stream.add([_p('F1', PurchaseStatus.purchased)]);
      await Future<void>.delayed(Duration.zero);
      stream.add([_p('F1', PurchaseStatus.restored)]);
      await Future<void>.delayed(Duration.zero);
      expect(calls, 1);
      expect(outcomes, isEmpty);

      gate.complete();
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
      expect(outcomes.single, isA<TipThanked>());

      stream.add([_p('F1', PurchaseStatus.purchased)]);
      await Future<void>.delayed(Duration.zero);
      expect(calls, 1);
      expect(outcomes, hasLength(1));
    });

    test('C-8 a finish that completes after its timeout is not thanked; '
        'only the redelivery is', () async {
      final stream = StreamController<List<PurchaseDetails>>();
      final slow = Completer<void>();
      var calls = 0;
      final outcomes = <TipOutcome>[];
      final listener = TipPurchaseListener(stream.stream, (_) {
        calls++;
        return calls == 1 ? slow.future : Future.value();
      }, finishTimeout: Duration.zero)..start();
      listener.outcomes.listen(outcomes.add);
      addTearDown(listener.dispose);

      stream.add([_p('L1', PurchaseStatus.purchased)]);
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
      slow.complete();
      await Future<void>.delayed(Duration.zero);
      expect(outcomes, isEmpty);

      stream.add([_p('L1', PurchaseStatus.purchased)]);
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
      expect(calls, 2);
      expect(outcomes.single, isA<TipThanked>());
    });

    test('C-8 a hung complete of an error still emits TipFailed', () async {
      final stream = StreamController<List<PurchaseDetails>>();
      final outcomes = <TipOutcome>[];
      final listener = TipPurchaseListener(
        stream.stream,
        (_) => Completer<void>().future,
        finishTimeout: Duration.zero,
      )..start();
      listener.outcomes.listen(outcomes.add);
      addTearDown(listener.dispose);

      stream.add([_p('E9', PurchaseStatus.error)]);
      await Future<void>.delayed(Duration.zero);
      await Future<void>.delayed(Duration.zero);
      expect(outcomes.single, isA<TipFailed>());
    });

    test('C-8 the finish and Play restore timeouts are bounded', () {
      expect(tipFinishTimeout, greaterThan(Duration.zero));
      expect(tipFinishTimeout, lessThanOrEqualTo(const Duration(minutes: 1)));
      expect(restoreTimeout, greaterThan(Duration.zero));
      expect(restoreTimeout, lessThanOrEqualTo(const Duration(minutes: 1)));
    });

    test('error completes when pending and emits TipFailed', () async {
      final r = _Rig();
      await r.send([_p('E1', PurchaseStatus.error)]);
      await r.send([_p('E2', PurchaseStatus.error, pendingComplete: false)]);
      expect(r.finished, ['E1']);
      expect(r.outcomes.whereType<TipFailed>(), hasLength(2));
    });

    test('canceled completes when pending, no event', () async {
      final r = _Rig();
      await r.send([_p('C1', PurchaseStatus.canceled)]);
      await r.send([_p('C2', PurchaseStatus.canceled, pendingComplete: false)]);
      expect(r.finished, ['C1']);
      expect(r.outcomes, isEmpty);
    });

    test('unknown product is ignored and not finished', () async {
      final r = _Rig();
      await r.send([_p('X', PurchaseStatus.purchased, product: 'other')]);
      expect(r.finished, isEmpty);
      expect(r.outcomes, isEmpty);
    });

    test('outcomes before a listener are buffered', () async {
      final s = StreamController<List<PurchaseDetails>>();
      final l = TipPurchaseListener(s.stream, (_) async {})..start();
      s.add([_p('B1', PurchaseStatus.purchased)]);
      await Future<void>.delayed(Duration.zero);
      expect(await l.outcomes.first, isA<TipThanked>());
    });
  });

  group('AC-1 gate', () {
    ProviderContainer container(IntegrationGate g) => ProviderContainer(
      overrides: [integrationGateProvider.overrideWithValue(g)],
    );

    test('open gate subscribes to the store stream', () async {
      var subscribed = 0;
      final c = container(_gate(open: true));
      addTearDown(c.dispose);
      startTipPurchaseListener(
        c,
        platform: TargetPlatform.android,
        storeFor: (_) => (
          purchases: Stream.multi((_) => subscribed++),
          finish: (_) async {},
        ),
      );
      expect(subscribed, 1);
      expect(c.read(tipPurchaseListenerProvider), isNotNull);
    });

    test('gate opening later starts once; closing stops it', () async {
      var built = 0;
      final gate = StateProvider<IntegrationGate>((_) => _gate(open: false));
      final c = ProviderContainer(
        overrides: [integrationGateProvider.overrideWith((r) => r.watch(gate))],
      );
      addTearDown(c.dispose);
      startTipPurchaseListener(
        c,
        platform: TargetPlatform.android,
        storeFor: (_) {
          built++;
          return (purchases: const Stream.empty(), finish: (_) async {});
        },
      );
      expect(built, 0);
      // Reading the gate flushes Riverpod's pending notifications.
      c.read(gate.notifier).state = _gate(open: true);
      c.read(integrationGateProvider);
      c.read(gate.notifier).state = _gate(open: true);
      c.read(integrationGateProvider);
      expect(built, 1);
      expect(c.read(tipPurchaseListenerProvider), isNotNull);
      c.read(gate.notifier).state = _gate(open: false);
      c.read(integrationGateProvider);
      expect(c.read(tipPurchaseListenerProvider), isNull);
    });

    test('a store that fails to build does not throw', () {
      final c = container(_gate(open: true));
      addTearDown(c.dispose);
      startTipPurchaseListener(
        c,
        platform: TargetPlatform.android,
        storeFor: (_) => throw StateError('billing unavailable'),
      );
      expect(c.read(tipPurchaseListenerProvider), isNull);
    });

    test('closed gate never builds or subscribes', () {
      var built = 0;
      final c = container(_gate(open: false));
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
  });

  group('AC-1 main order, AC-3, AC-4', () {
    test('main starts the listener before runApp', () {
      final src = File('lib/main.dart').readAsStringSync();
      final start = src.indexOf('startTipPurchaseListener(');
      expect(start, greaterThan(-1));
      expect(start, lessThan(src.indexOf('runApp(')));
    });

    test('product ids are the three fixed ids', () {
      expect(tipProductIds, {'simian.tip.3', 'simian.tip.5', 'simian.tip.10'});
    });

    test('no simian.tip key in config files', () {
      for (final f in Directory('config').listSync().whereType<File>()) {
        expect(f.readAsStringSync(), isNot(contains('simian.tip')));
      }
    });

    test('features/tip imports no api, drift or store', () {
      final bad = RegExp(
        r'''import\s+['"][^'"]*(simian_api|core/api|drift|core/store)''',
      );
      final files = Directory('lib/features/tip')
          .listSync(recursive: true)
          .whereType<File>()
          .where((f) => f.path.endsWith('.dart'));
      expect(files, isNotEmpty);
      for (final f in files) {
        expect(bad.hasMatch(f.readAsStringSync()), isFalse, reason: f.path);
      }
    });
  });
}
