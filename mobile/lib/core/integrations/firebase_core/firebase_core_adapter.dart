import 'package:firebase_core/firebase_core.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../integration_gate.dart';

/// How long Firebase may take to start before the app stays a guest (C-8).
const firebaseStartTimeout = Duration(seconds: 30);

/// Starts the default Firebase app at most once per process; a failure stays
/// failed until restart. Tests override it (T-3).
final firebaseInitializerProvider = Provider<Future<void> Function()>((ref) {
  Future<void>? once;
  return () => once ??= Firebase.initializeApp().then((_) {});
});

/// Whether Firebase is running. `Firebase.initializeApp` is called only here,
/// and only once the gate enables `firebase_core` (AD-21, NFR-P6). Missing
/// native config, any start failure or a start that takes longer than
/// [firebaseStartTimeout] gives `false`, so the app stays a
/// guest (C-8).
final firebaseReadyProvider = FutureProvider<bool>((ref) async {
  final on = ref.watch(
    integrationGateProvider.select((g) => g.enabled(Adapter.firebaseCore)),
  );
  if (!on) return false;
  try {
    await ref.read(firebaseInitializerProvider)().timeout(firebaseStartTimeout);
    return true;
  } on Object {
    return false;
  }
});
