import 'package:firebase_auth/firebase_auth.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../auth/sign_in_method.dart';
import '../auth_google/google_sign_in_adapter.dart';
import '../firebase_core/firebase_core_adapter.dart';
import '../integration_gate.dart';

/// [AuthBackend] over Firebase Auth.
class FirebaseAuthBackend implements AuthBackend {
  FirebaseAuthBackend(this._auth);

  final FirebaseAuth _auth;

  @override
  bool get isSignedIn => _auth.currentUser != null;

  @override
  Stream<bool> get signedIn => _auth.authStateChanges().map((u) => u != null);

  @override
  Future<String?> idToken({bool forceRefresh = false}) async =>
      _auth.currentUser?.getIdToken(forceRefresh);

  @override
  Future<void> signOut() => _auth.signOut();
}

/// Builds the Firebase-backed [AuthBackend]; tests override it with a fake.
final authBackendFactoryProvider = Provider<AuthBackend Function()>(
  (ref) =>
      () => FirebaseAuthBackend(FirebaseAuth.instance),
);

/// The auth backend, or `null` (guest only) unless `auth.enabled` is on for
/// approved rows and Firebase has started (AD-21, C-8).
final authBackendProvider = Provider<AuthBackend?>((ref) {
  final on = ref.watch(
    integrationGateProvider.select(
      (g) => g.keyOn('auth.enabled') && g.enabled(Adapter.auth),
    ),
  );
  if (!on) return null;
  if (ref.watch(firebaseReadyProvider).valueOrNull != true) return null;
  try {
    return ref.watch(authBackendFactoryProvider)();
  } on Object {
    return null;
  }
});

/// The platform the sign-in rules apply to; tests override it.
final targetPlatformProvider = Provider<TargetPlatform>(
  (ref) => defaultTargetPlatform,
);

/// The adapter of each method that has one (Apple and Facebook arrive in
/// stories 4-7 and 4-6). A factory runs only for a method the gate allows.
final signInAdapterFactoriesProvider =
    Provider<Map<SignInMethod, SignInMethodAdapter Function()>>(
      (ref) => {SignInMethod.google: GoogleSignInAdapter.new},
    );

/// The sign-in adapters to offer, in display order: none without a backend;
/// otherwise each method whose `/config` key is on for approved rows and that
/// has an adapter, under the platform rules of [signInMethodsFor].
final signInAdaptersProvider = Provider<List<SignInMethodAdapter>>((ref) {
  if (ref.watch(authBackendProvider) == null) return const [];
  final gate = ref.watch(integrationGateProvider);
  final factories = ref.watch(signInAdapterFactoriesProvider);
  final methods = signInMethodsFor(
    ref.watch(targetPlatformProvider),
    (m) => gate.keyOn(m.configKey) && factories.containsKey(m),
  );
  final adapters = <SignInMethodAdapter>[];
  for (final m in methods) {
    try {
      adapters.add(factories[m]!());
    } on Object {
      // An SDK that cannot start is simply absent (C-8).
    }
  }
  return adapters;
});
