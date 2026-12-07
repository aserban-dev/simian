// QA (story 4-5, AC-3): the Google adapter end to end over fakes of the
// Google Sign-In and Firebase Auth SDKs (T-3: no platform channel, no
// network). Each test injects its own `GoogleSignIn` fake, and the adapter
// starts each instance once, so the tests are independent of order (T-5).
import 'dart:async';

import 'package:fake_async/fake_async.dart';
import 'package:firebase_auth/firebase_auth.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:google_sign_in/google_sign_in.dart';
import 'package:simian/core/auth/sign_in_method.dart';
import 'package:simian/core/integrations/auth_google/google_sign_in_adapter.dart';

class _FakeAccount extends Fake implements GoogleSignInAccount {
  _FakeAccount(this.idToken);

  final String? idToken;

  @override
  GoogleSignInAuthentication get authentication =>
      GoogleSignInAuthentication(idToken: idToken);
}

class _FakeGoogle extends Fake implements GoogleSignIn {
  var initializeCalls = 0;
  var authenticateCalls = 0;
  Object? initializeError;
  Object? authenticateError;

  /// Set to make `initialize` never complete.
  var initializeHangs = false;
  String? idToken = 'google-id-token';

  @override
  Future<void> initialize({
    String? clientId,
    String? serverClientId,
    String? nonce,
    String? hostedDomain,
  }) async {
    initializeCalls++;
    if (initializeHangs) return Completer<void>().future;
    if (initializeError != null) throw initializeError!;
  }

  @override
  Future<GoogleSignInAccount> authenticate({
    List<String> scopeHint = const <String>[],
  }) async {
    authenticateCalls++;
    if (authenticateError != null) throw authenticateError!;
    return _FakeAccount(idToken);
  }
}

class _FakeUserCredential extends Fake implements UserCredential {}

class _FakeFirebaseAuth extends Fake implements FirebaseAuth {
  final credentials = <AuthCredential>[];
  Object? error;

  /// Set to make the credential exchange never complete.
  var hangs = false;

  @override
  Future<UserCredential> signInWithCredential(AuthCredential credential) async {
    credentials.add(credential);
    if (hangs) return Completer<UserCredential>().future;
    if (error != null) throw error!;
    return _FakeUserCredential();
  }
}

void main() {
  late _FakeGoogle google;
  late _FakeFirebaseAuth auth;
  late GoogleSignInAdapter adapter;

  setUp(() {
    google = _FakeGoogle();
    auth = _FakeFirebaseAuth();
    adapter = GoogleSignInAdapter(auth: auth, google: google);
  });

  test('AC-3 the adapter is the Google method', () {
    expect(adapter.method, SignInMethod.google);
  });

  test(
    'AC-3 a failed Google start fails and is retried on the next tap',
    () async {
      google.initializeError = Exception('no play services');
      expect(await adapter.signInWithProvider(), SignInOutcome.failed);
      expect(google.authenticateCalls, 0);
      expect(auth.credentials, isEmpty);

      google.initializeError = null;
      expect(await adapter.signInWithProvider(), SignInOutcome.success);
      expect(google.initializeCalls, 2, reason: 'the failed start is retried');
    },
  );

  test('AC-3 Google starts once for its GoogleSignIn instance', () async {
    expect(await adapter.signInWithProvider(), SignInOutcome.success);
    final again = GoogleSignInAdapter(auth: auth, google: google);
    expect(await again.signInWithProvider(), SignInOutcome.success);
    expect(google.initializeCalls, 1);
    expect(google.authenticateCalls, 2);
  });

  test('AC-3 a Google start that hangs fails after googleStartTimeout '
      '(C-8)', () {
    fakeAsync((async) {
      google.initializeHangs = true;
      SignInOutcome? outcome;
      unawaited(adapter.signInWithProvider().then((o) => outcome = o));
      async.elapse(googleStartTimeout - const Duration(milliseconds: 1));
      expect(outcome, isNull);
      async.elapse(const Duration(milliseconds: 1));
      expect(outcome, SignInOutcome.failed);
      expect(google.authenticateCalls, 0);

      google.initializeHangs = false;
      unawaited(adapter.signInWithProvider().then((o) => outcome = o));
      async.flushMicrotasks();
      expect(outcome, SignInOutcome.success);
      expect(google.initializeCalls, 2, reason: 'the timed-out start retries');
    });
  });

  test('AC-3 a Firebase exchange that hangs fails after '
      'credentialExchangeTimeout (C-8)', () {
    fakeAsync((async) {
      auth.hangs = true;
      SignInOutcome? outcome;
      unawaited(adapter.signInWithProvider().then((o) => outcome = o));
      async.elapse(credentialExchangeTimeout - const Duration(milliseconds: 1));
      expect(outcome, isNull);
      async.elapse(const Duration(milliseconds: 1));
      expect(outcome, SignInOutcome.failed);
    });
  });

  test('AC-3 success exchanges the Google ID token for a Firebase '
      'credential', () async {
    expect(await adapter.signInWithProvider(), SignInOutcome.success);
    expect(auth.credentials, hasLength(1));
    final credential = auth.credentials.single as OAuthCredential;
    expect(credential.providerId, 'google.com');
    expect(credential.idToken, 'google-id-token');
  });

  test('AC-3 a user cancel in Google is cancelled, with no Firebase '
      'call', () async {
    google.authenticateError = const GoogleSignInException(
      code: GoogleSignInExceptionCode.canceled,
    );
    expect(await adapter.signInWithProvider(), SignInOutcome.cancelled);
    expect(auth.credentials, isEmpty);
  });

  test('AC-3 another Google error fails', () async {
    google.authenticateError = const GoogleSignInException(
      code: GoogleSignInExceptionCode.clientConfigurationError,
    );
    expect(await adapter.signInWithProvider(), SignInOutcome.failed);
    expect(auth.credentials, isEmpty);
  });

  test('AC-3 no Google ID token fails, with no Firebase call', () async {
    google.idToken = null;
    expect(await adapter.signInWithProvider(), SignInOutcome.failed);
    expect(auth.credentials, isEmpty);
  });

  test('AC-3 a failed Firebase exchange fails', () async {
    auth.error = FirebaseAuthException(code: 'invalid-credential');
    expect(await adapter.signInWithProvider(), SignInOutcome.failed);
    expect(auth.credentials, hasLength(1));
  });
}
