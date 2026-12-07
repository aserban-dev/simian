import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/integrations/auth_google/google_sign_in_adapter.dart';
import 'package:google_sign_in/google_sign_in.dart';
import 'package:simian/core/auth/sign_in_method.dart';

/// Story 4-5 lints: which files may start Firebase, use the auth SDKs, sign
/// in, clear the `user` scope or show the account sheet.

/// The code of [source] with `//` comments removed.
String _code(String source) => source
    .split('\n')
    .map((l) => l.replaceFirst(RegExp(r'//.*$'), ''))
    .join('\n');

Map<String, String> _libFiles() => {
  for (final f in Directory('lib').listSync(recursive: true))
    if (f is File && f.path.endsWith('.dart') && !f.path.endsWith('.g.dart'))
      f.path.replaceAll(r'\', '/'): _code(f.readAsStringSync()),
};

/// Files in lib/ whose code matches [pattern] and whose path is not allowed.
List<String> _offenders(RegExp pattern, bool Function(String path) allowed) => [
  for (final e in _libFiles().entries)
    if (pattern.hasMatch(e.value) && !allowed(e.key)) e.key,
];

void main() {
  test(
    'AC-6 Firebase.initializeApp only in core/integrations/firebase_core/',
    () {
      expect(
        _offenders(
          RegExp(r'Firebase\.initializeApp'),
          (p) => p.startsWith('lib/core/integrations/firebase_core/'),
        ),
        isEmpty,
      );
    },
  );

  test('AC-6 Firebase and Google SDKs only in core/integrations/', () {
    expect(
      _offenders(
        RegExp(r'\bFirebaseAuth\b|\bGoogleSignIn\w*|\bGoogleAuthProvider\b'),
        (p) =>
            p.startsWith('lib/core/integrations/auth/') ||
            p.startsWith('lib/core/integrations/auth_google/'),
      ),
      isEmpty,
    );
    expect(
      _offenders(
        RegExp(r'''import 'package:(firebase_auth|google_sign_in)/'''),
        (p) =>
            p.startsWith('lib/core/integrations/auth/') ||
            p.startsWith('lib/core/integrations/auth_google/'),
      ),
      isEmpty,
    );
    expect(
      _offenders(
        RegExp(r'''import 'package:firebase_core/'''),
        (p) => p.startsWith('lib/core/integrations/firebase_core/'),
      ),
      isEmpty,
    );
  });

  test('AC-6 only UserSession clears the user scope', () {
    expect(
      _offenders(
        RegExp(r'clearScope\(\s*StoreScope\.user\s*\)'),
        (p) => p == 'lib/core/auth/user_session.dart',
      ),
      isEmpty,
    );
  });

  test('AC-6 only UserSession runs a sign-in adapter or signs out', () {
    expect(
      _offenders(
        RegExp(r'\.signInWithProvider\('),
        (p) => p == 'lib/core/auth/user_session.dart',
      ),
      isEmpty,
    );
    expect(
      _offenders(
        RegExp(r'signInWithCredential\('),
        (p) => p.startsWith('lib/core/integrations/auth_'),
      ),
      isEmpty,
    );
    expect(
      _offenders(
        RegExp(r'\.signOut\('),
        (p) =>
            p == 'lib/core/auth/user_session.dart' ||
            p.startsWith('lib/core/integrations/auth'),
      ),
      isEmpty,
    );
  });

  test('AC-1 only requireAccount shows the account sheet', () {
    expect(
      _offenders(
        RegExp(r'showAccountSheet\('),
        (p) =>
            p == 'lib/features/onboarding_prompt/ui/account_sheet.dart' ||
            p == 'lib/features/onboarding_prompt/ui/require_account.dart',
      ),
      isEmpty,
    );
    expect(
      _offenders(
        RegExp(r'\bAccountSheet\('),
        (p) => p == 'lib/features/onboarding_prompt/ui/account_sheet.dart',
      ),
      isEmpty,
    );
  });

  test('the lints see a planted violation', () {
    expect(
      RegExp(
        r'clearScope\(\s*StoreScope\.user\s*\)',
      ).hasMatch(_code('db.clearScope(StoreScope.user);')),
      isTrue,
    );
    expect(
      RegExp(
        r'clearScope\(\s*StoreScope\.user\s*\)',
      ).hasMatch(_code('// db.clearScope(StoreScope.user);')),
      isFalse,
    );
  });

  group('AC-3 Google outcome mapping', () {
    test('a user cancel is cancelled', () {
      expect(
        googleOutcomeOf(
          const GoogleSignInException(code: GoogleSignInExceptionCode.canceled),
        ),
        SignInOutcome.cancelled,
      );
    });

    test('anything else is failed', () {
      expect(
        googleOutcomeOf(
          const GoogleSignInException(
            code: GoogleSignInExceptionCode.interrupted,
          ),
        ),
        SignInOutcome.failed,
      );
      expect(googleOutcomeOf(StateError('x')), SignInOutcome.failed);
    });
  });
}
