import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian/core/auth/sign_in_method.dart';
import 'package:simian/core/integrations/auth/firebase_auth_backend.dart';

/// An in-memory [AuthBackend] (T-3): no Firebase, no platform channel.
class FakeAuthBackend implements AuthBackend {
  FakeAuthBackend({List<String>? tokens})
    : tokens = tokens ?? ['token-1', 'token-2', 'token-3'];

  /// Tokens handed out in order: the first for normal calls, the next one
  /// for each forced refresh.
  final List<String> tokens;
  var _token = 0;
  var _on = false;
  final _changes = StreamController<bool>.broadcast();

  var signOutCalls = 0;
  var refreshCalls = 0;

  /// Set to make every token read never complete.
  var tokenHangs = false;

  /// Thrown by a forced refresh when set.
  Object? refreshError;

  /// Set to make a forced refresh give no token.
  var refreshGivesNull = false;

  @override
  bool get isSignedIn => _on;

  void setSignedIn(bool on) {
    _on = on;
    _changes.add(on);
  }

  @override
  Stream<bool> get signedIn {
    late StreamController<bool> c;
    StreamSubscription<bool>? sub;
    c = StreamController<bool>(
      onListen: () {
        c.add(_on);
        sub = _changes.stream.listen(c.add);
      },
      onCancel: () => sub?.cancel(),
    );
    return c.stream;
  }

  @override
  Future<String?> idToken({bool forceRefresh = false}) async {
    if (tokenHangs) return Completer<String?>().future;
    if (!_on) return null;
    if (forceRefresh) {
      refreshCalls++;
      if (refreshError != null) throw refreshError!;
      if (refreshGivesNull) return null;
      _token = (_token + 1).clamp(0, tokens.length - 1);
    }
    return tokens[_token];
  }

  @override
  Future<void> signOut() async {
    signOutCalls++;
    setSignedIn(false);
  }
}

/// A [SignInMethodAdapter] that answers [outcome] (or throws [error]) and
/// signs [backend] in on success.
class FakeSignInAdapter implements SignInMethodAdapter {
  FakeSignInAdapter(
    this.method,
    this.backend, {
    this.outcome = SignInOutcome.success,
    this.error,
  });

  @override
  final SignInMethod method;
  final FakeAuthBackend backend;
  SignInOutcome outcome;
  Object? error;
  var calls = 0;

  /// Completes the next call when set, so a test can look at the busy state.
  Completer<void>? gate;

  @override
  Future<SignInOutcome> signInWithProvider() async {
    calls++;
    await gate?.future;
    if (error != null) throw error!;
    if (outcome == SignInOutcome.success) backend.setSignedIn(true);
    return outcome;
  }
}

/// Overrides that make the session use [backend] and [adapters] directly.
List<Override> authOverrides(
  FakeAuthBackend backend,
  List<SignInMethodAdapter> adapters, {
  TargetPlatform platform = TargetPlatform.android,
}) => [
  authBackendProvider.overrideWithValue(backend),
  signInAdaptersProvider.overrideWithValue(adapters),
  targetPlatformProvider.overrideWithValue(platform),
];
