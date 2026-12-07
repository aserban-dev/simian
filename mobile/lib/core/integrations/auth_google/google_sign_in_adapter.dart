import 'package:firebase_auth/firebase_auth.dart';
import 'package:google_sign_in/google_sign_in.dart';

import '../../auth/sign_in_method.dart';

/// How long `GoogleSignIn.initialize` may take (C-8). The interactive
/// `authenticate` has no timeout: the user may take their time.
const googleStartTimeout = Duration(seconds: 30);

/// How long the Firebase credential exchange may take (C-8); a hung exchange
/// must not leave the account sheet busy.
const credentialExchangeTimeout = Duration(seconds: 30);

/// Google Sign-In, exchanged for a Firebase credential (FR-4). Built only
/// when the gate turns `auth.providers.google` on.
class GoogleSignInAdapter implements SignInMethodAdapter {
  GoogleSignInAdapter({FirebaseAuth? auth, GoogleSignIn? google})
    : _auth = auth ?? FirebaseAuth.instance,
      _google = google ?? GoogleSignIn.instance;

  final FirebaseAuth _auth;
  final GoogleSignIn _google;

  /// `GoogleSignIn.initialize` must run once per [GoogleSignIn] (the app
  /// uses the process-wide `GoogleSignIn.instance`) before `authenticate`; a
  /// failed or timed-out start is retried on the next tap.
  static final _started = Expando<Future<void>>('GoogleSignIn.initialize');

  @override
  SignInMethod get method => SignInMethod.google;

  @override
  Future<SignInOutcome> signInWithProvider() async {
    try {
      final start = _started[_google] ??= _google.initialize().timeout(
        googleStartTimeout,
      );
      try {
        await start;
      } on Object {
        if (identical(_started[_google], start)) _started[_google] = null;
        rethrow;
      }
      final account = await _google.authenticate();
      final idToken = account.authentication.idToken;
      if (idToken == null) return SignInOutcome.failed;
      await _auth
          .signInWithCredential(GoogleAuthProvider.credential(idToken: idToken))
          .timeout(credentialExchangeTimeout);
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
