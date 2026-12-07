import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../integrations/auth/firebase_auth_backend.dart';
import '../store/app_database.dart';
import 'sign_in_method.dart';

/// How long a token read or refresh may take before the call goes out as a
/// guest's (C-8): a hung refresh must not stall every bearer request.
const idTokenTimeout = Duration(seconds: 15);

/// Whether the app runs as a guest or for a signed-in user.
enum SessionStatus { guest, signedIn }

/// The user session (FR-1–FR-6): the only code that signs in or clears the
/// `user` scope (a lint test checks). With no auth backend (auth off or not
/// approved) it stays [SessionStatus.guest] and touches nothing.
class UserSession extends Notifier<SessionStatus> {
  @override
  SessionStatus build() {
    final backend = ref.watch(authBackendProvider);
    if (backend == null) return SessionStatus.guest;
    final sub = backend.signedIn.listen((on) {
      // Firebase ended the session itself (revoked or disabled user):
      // the previous user's data must not stay on the device.
      if (!on && state == SessionStatus.signedIn) {
        unawaited(_clearUserScope());
      }
      state = on ? SessionStatus.signedIn : SessionStatus.guest;
    }, onError: (Object _) {});
    ref.onDispose(sub.cancel);
    return backend.isSignedIn ? SessionStatus.signedIn : SessionStatus.guest;
  }

  /// Signs in with [method]'s adapter. A thrown error is a failure; a user
  /// cancel is not (FR-4.AC-3). The session is [SessionStatus.signedIn] when
  /// this returns [SignInOutcome.success].
  Future<SignInOutcome> signIn(SignInMethod method) async {
    if (ref.read(authBackendProvider) == null) return SignInOutcome.failed;
    final adapter = ref
        .read(signInAdaptersProvider)
        .where((a) => a.method == method)
        .firstOrNull;
    if (adapter == null) return SignInOutcome.failed;
    SignInOutcome outcome;
    try {
      outcome = await adapter.signInWithProvider();
    } on Object {
      outcome = SignInOutcome.failed;
    }
    if (outcome == SignInOutcome.success) state = SessionStatus.signedIn;
    return outcome;
  }

  /// The ID token for a bearer call, or `null` for a guest or when the
  /// backend cannot give one within [idTokenTimeout]. Never logged or stored
  /// (C-9).
  Future<String?> idToken({bool forceRefresh = false}) async {
    if (state != SessionStatus.signedIn) return null;
    final backend = ref.read(authBackendProvider);
    if (backend == null) return null;
    try {
      return await backend
          .idToken(forceRefresh: forceRefresh)
          .timeout(idTokenTimeout);
    } on Object {
      return null;
    }
  }

  /// The server no longer accepts the session (a 401 `unauthenticated` that
  /// persists after a forced refresh): signs the backend out, clears the
  /// `user` scope and returns to [SessionStatus.guest].
  Future<void> expire() async {
    final backend = ref.read(authBackendProvider);
    try {
      await backend?.signOut();
    } on Object {
      // The local session ends anyway.
    }
    state = SessionStatus.guest;
    await _clearUserScope();
  }

  Future<void> _clearUserScope() async {
    try {
      await ref.read(appDatabaseProvider).clearScope(StoreScope.user);
    } on Object {
      // A failed clear must not break the caller; the next clear retries.
    }
  }
}

final userSessionProvider = NotifierProvider<UserSession, SessionStatus>(
  UserSession.new,
);

/// The sign-in methods the account sheet offers, in display order.
final availableSignInMethodsProvider = Provider<List<SignInMethod>>(
  (ref) => [for (final a in ref.watch(signInAdaptersProvider)) a.method],
);
