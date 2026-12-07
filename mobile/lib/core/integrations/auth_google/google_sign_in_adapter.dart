import 'package:firebase_auth/firebase_auth.dart';
import 'package:google_sign_in/google_sign_in.dart';

import '../../auth/sign_in_method.dart';

/// Google Sign-In, exchanged for a Firebase credential (FR-4). Built only
/// when the gate turns `auth.providers.google` on.
class GoogleSignInAdapter implements SignInMethodAdapter {
  GoogleSignInAdapter({FirebaseAuth? auth, GoogleSignIn? google})
    : _auth = auth ?? FirebaseAuth.instance,
      _google = google ?? GoogleSignIn.instance;

  final FirebaseAuth _auth;
  final GoogleSignIn _google;

  /// `GoogleSignIn.initialize` must run once per process before
  /// `authenticate`; a failed start is retried on the next tap.
  static Future<void>? _initialized;

  @override
  SignInMethod get method => SignInMethod.google;

  @override
  Future<SignInOutcome> signInWithProvider() async {
    try {
      try {
        await (_initialized ??= _google.initialize());
      } on Object {
        _initialized = null;
        rethrow;
      }
      final account = await _google.authenticate();
      final idToken = account.authentication.idToken;
      if (idToken == null) return SignInOutcome.failed;
      await _auth.signInWithCredential(
        GoogleAuthProvider.credential(idToken: idToken),
      );
      return SignInOutcome.success;
    } on Object catch (e) {
      return googleOutcomeOf(e);
    }
  }
}

/// A user cancel in the Google flow is [SignInOutcome.cancelled]; anything
/// else thrown is [SignInOutcome.failed] (FR-4.AC-3).
SignInOutcome googleOutcomeOf(Object error) =>
    error is GoogleSignInException &&
        error.code == GoogleSignInExceptionCode.canceled
    ? SignInOutcome.cancelled
    : SignInOutcome.failed;
