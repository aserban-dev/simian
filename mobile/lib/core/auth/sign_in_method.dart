import 'package:flutter/foundation.dart';

/// The sign-in methods of FR-4, each switched by its `/config` key (AD-15).
enum SignInMethod {
  apple('auth.providers.apple'),
  google('auth.providers.google'),
  facebook('auth.providers.facebook');

  const SignInMethod(this.configKey);

  /// The client switch in `GET /config` that turns this method on.
  final String configKey;
}

/// How a provider sign-in ended. A user cancel is not a failure (FR-4.AC-3).
enum SignInOutcome { success, cancelled, failed }

/// One provider's sign-in flow. Implementations live only in
/// `core/integrations/auth_<method>/`; only `UserSession` calls them.
abstract interface class SignInMethodAdapter {
  SignInMethod get method;

  /// Runs the provider flow and signs in to the auth backend with its
  /// credential. Never throws a user cancel; may throw on failure.
  Future<SignInOutcome> signInWithProvider();
}

/// The identity backend port (Firebase Auth behind `core/integrations/auth/`).
abstract interface class AuthBackend {
  /// Whether a user is signed in now (restored sessions included).
  bool get isSignedIn;

  /// Whether a user is signed in; emits the current state on subscribe.
  Stream<bool> get signedIn;

  /// The current ID token, refreshed first when [forceRefresh] is set;
  /// `null` when nobody is signed in. Never log or store it (C-9).
  Future<String?> idToken({bool forceRefresh = false});

  Future<void> signOut();
}

/// The methods to list, in order, for [platform], given which methods are
/// [available] (approved, switched on and with an adapter).
///
/// iOS lists Apple first, and Google or Facebook only when Apple is also
/// available (App Store guideline 4.8, FR-4.AC-1). Other platforms never
/// list Apple (FR-4.AC-2).
List<SignInMethod> signInMethodsFor(
  TargetPlatform platform,
  bool Function(SignInMethod method) available,
) {
  if (platform == TargetPlatform.iOS) {
    if (!available(SignInMethod.apple)) return const [];
    return [
      SignInMethod.apple,
      for (final m in const [SignInMethod.google, SignInMethod.facebook])
        if (available(m)) m,
    ];
  }
  return [
    for (final m in const [SignInMethod.google, SignInMethod.facebook])
      if (available(m)) m,
  ];
}
