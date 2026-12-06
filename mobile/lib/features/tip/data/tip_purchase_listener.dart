import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:in_app_purchase/in_app_purchase.dart';

import '../../../core/integrations/integration_gate.dart';
import '../../../core/integrations/tips_apple/apple_tip_store.dart';
import '../../../core/integrations/tips_google/google_tip_store.dart';
import 'tip_products.dart';

/// What the tip UI (story 10-5) hears about a store transaction.
sealed class TipOutcome {
  const TipOutcome();
}

/// The tip was finished or consumed; show the thank-you once.
class TipThanked extends TipOutcome {
  const TipThanked(this.productId);
  final String productId;
}

/// Waiting for approval (Ask to Buy); no thank-you yet.
class TipPending extends TipOutcome {
  const TipPending(this.productId);
  final String productId;
}

/// The store reported an error.
class TipFailed extends TipOutcome {
  const TipFailed(this.productId);
  final String productId;
}

/// Finishes (iOS) or consumes (Android) a purchase; throws on failure.
typedef FinishPurchase = Future<void> Function(PurchaseDetails purchase);

/// How long one finish/consume call may take (C-8). On timeout the
/// transaction is released, not thanked, and the store redelivers it.
const tipFinishTimeout = Duration(seconds: 30);

/// Completes every tip transaction, then emits one outcome. Platform
/// neutral: the store stream and the finish call are injected.
class TipPurchaseListener {
  TipPurchaseListener(
    this._purchases,
    FinishPurchase finish, {
    Duration finishTimeout = tipFinishTimeout,
  }) : _finish = ((p) => finish(p).timeout(finishTimeout));

  final Stream<List<PurchaseDetails>> _purchases;
  final FinishPurchase _finish;
  final _outcomes = StreamController<TipOutcome>();
  final _handled = <String>{};
  final _inFlight = <String>{};
  StreamSubscription<List<PurchaseDetails>>? _sub;

  /// Single-subscription: outcomes before the first listener are buffered.
  Stream<TipOutcome> get outcomes => _outcomes.stream;

  bool get started => _sub != null;

  void start() {
    _sub ??= _purchases.listen((batch) {
      for (final p in batch) {
        unawaited(_handle(p));
      }
    }, onError: (Object _) {});
  }

  Future<void> dispose() async {
    await _sub?.cancel();
    _sub = null;
    await _outcomes.close();
  }

  void _emit(TipOutcome o) {
    if (!_outcomes.isClosed) _outcomes.add(o);
  }

  Future<void> _handle(PurchaseDetails p) async {
    if (!tipProductIds.contains(p.productID)) return;
    switch (p.status) {
      case PurchaseStatus.pending:
        _emit(TipPending(p.productID));
      case PurchaseStatus.purchased:
      case PurchaseStatus.restored:
        // No stable id: finish without dedup rather than block a real tip.
        final raw = p.purchaseID;
        final id = (raw == null || raw.isEmpty) ? null : raw;
        if (id != null && (_handled.contains(id) || !_inFlight.add(id))) {
          return;
        }
        try {
          await _finish(p);
          if (id != null) _handled.add(id);
          _emit(TipThanked(p.productID));
        } catch (_) {
          // Not thanked and not marked handled: the store redelivers it.
        } finally {
          if (id != null) _inFlight.remove(id);
        }
      case PurchaseStatus.error:
        await _completeQuietly(p);
        _emit(TipFailed(p.productID));
      case PurchaseStatus.canceled:
        await _completeQuietly(p);
    }
  }

  Future<void> _completeQuietly(PurchaseDetails p) async {
    if (!p.pendingCompletePurchase) return;
    try {
      await _finish(p);
    } catch (_) {}
  }
}

/// A store's purchase stream and its finish call.
typedef TipStore = ({
  Stream<List<PurchaseDetails>> purchases,
  FinishPurchase finish,
});

/// The running listener, once the gate has opened.
final tipPurchaseListenerProvider = StateProvider<TipPurchaseListener?>(
  (ref) => null,
);

TipStore _platformStore(TargetPlatform platform) => switch (platform) {
  TargetPlatform.iOS => appleTipStore(),
  _ => googleTipStore(),
};

/// Starts the listener as soon as the gate opens for this platform's
/// adapter. The store SDK is not touched while the gate is closed
/// (AD-21, fail closed). Call before `runApp`.
void startTipPurchaseListener(
  ProviderContainer container, {
  TargetPlatform? platform,
  TipStore Function(TargetPlatform platform)? storeFor,
}) {
  final target = platform ?? defaultTargetPlatform;
  final adapter = switch (target) {
    TargetPlatform.iOS => Adapter.tipsApple,
    TargetPlatform.android => Adapter.tipsGoogle,
    _ => null,
  };
  if (adapter == null) return;
  container.listen<IntegrationGate>(integrationGateProvider, (_, gate) {
    _maybeStart(container, gate, adapter, target, storeFor ?? _platformStore);
  }, fireImmediately: true);
}

void _maybeStart(
  ProviderContainer container,
  IntegrationGate gate,
  Adapter adapter,
  TargetPlatform target,
  TipStore Function(TargetPlatform) storeFor,
) {
  final running = container.read(tipPurchaseListenerProvider);
  if (!gate.enabled(adapter)) {
    // Kill switch (S-8): stop listening when the gate closes.
    if (running != null) {
      container.read(tipPurchaseListenerProvider.notifier).state = null;
      unawaited(running.dispose());
    }
    return;
  }
  if (running != null) return;
  final TipStore store;
  try {
    store = storeFor(target);
  } catch (_) {
    return; // Billing unavailable: tips degrade, the app still starts (C-8).
  }
  final listener = TipPurchaseListener(store.purchases, store.finish)..start();
  container.read(tipPurchaseListenerProvider.notifier).state = listener;
}
