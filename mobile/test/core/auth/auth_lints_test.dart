import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/integrations/auth_google/google_sign_in_adapter.dart';
import 'package:google_sign_in/google_sign_in.dart';
import 'package:simian/core/auth/sign_in_method.dart';

/// Story 4-5 lints: which files may start Firebase, use the auth SDKs, sign
/// in, clear the `user` scope or show the account sheet.

/// The code of [source] with `//` comments removed. A `//` counts only at
/// the start of a line or after whitespace, so `https://` in a string stays.
String _code(String source) => source
    .split('\n')
    .map((l) => l.replaceFirst(RegExp(r'(^|\s)//.*$'), ''))
    .join('\n');

final _initializeApp = RegExp(r'Firebase\.initializeApp');
final _authSdkSymbol = RegExp(
  r'\bFirebaseAuth\b|\bGoogleSignIn\w*|\bGoogleAuthProvider\b',
);
final _authSdkImport = RegExp(
  r'''import 'package:(firebase_auth|google_sign_in)/''',
);
final _coreImport = RegExp(r'''import 'package:firebase_core/''');
final _clearUser = RegExp(r'clearScope\(\s*StoreScope\.user\s*\)');
final _runAdapter = RegExp(r'\.signInWithProvider\(');
final _credential = RegExp(r'signInWithCredential\(');
final _signOut = RegExp(r'\.signOut\(');
final _showSheet = RegExp(r'\bshowAccountSheet\b');
final _sheetWidget = RegExp(r'\bAccountSheet\b');

/// The files that may show the account sheet (AC-1).
bool _sheetFile(String p) =>
    p == 'lib/features/onboarding_prompt/ui/account_sheet.dart' ||
    p == 'lib/features/onboarding_prompt/ui/require_account.dart';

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
          _initializeApp,
          (p) => p.startsWith('lib/core/integrations/firebase_core/'),
        ),
        isEmpty,
      );
    },
  );

  test('AC-6 Firebase and Google SDKs only in core/integrations/', () {
    expect(
      _offenders(
        _authSdkSymbol,
        (p) =>
            p.startsWith('lib/core/integrations/auth/') ||
            p.startsWith('lib/core/integrations/auth_google/'),
      ),
      isEmpty,
    );
    expect(
      _offenders(
        _authSdkImport,
        (p) =>
            p.startsWith('lib/core/integrations/auth/') ||
            p.startsWith('lib/core/integrations/auth_google/'),
      ),
      isEmpty,
    );
    expect(
      _offenders(
        _coreImport,
        (p) => p.startsWith('lib/core/integrations/firebase_core/'),
      ),
      isEmpty,
    );
  });

  test('AC-6 only UserSession clears the user scope', () {
    expect(
      _offenders(_clearUser, (p) => p == 'lib/core/auth/user_session.dart'),
      isEmpty,
    );
  });

  test('AC-6 only UserSession runs a sign-in adapter or signs out', () {
    expect(
      _offenders(_runAdapter, (p) => p == 'lib/core/auth/user_session.dart'),
      isEmpty,
    );
    expect(
      _offenders(
        _credential,
        (p) => p.startsWith('lib/core/integrations/auth_'),
      ),
      isEmpty,
    );
    expect(
      _offenders(
        _signOut,
        (p) =>
            p == 'lib/core/auth/user_session.dart' ||
            p.startsWith('lib/core/integrations/auth'),
      ),
      isEmpty,
    );
  });

  test('AC-1 only requireAccount shows the account sheet', () {
    expect(_offenders(_showSheet, _sheetFile), isEmpty);
    expect(_offenders(_sheetWidget, _sheetFile), isEmpty);
  });

  test('AC-1 AC-6 every lint sees a planted violation', () {
    final planted = {
      _initializeApp: 'await Firebase.initializeApp();',
      _authSdkSymbol: 'final a = FirebaseAuth.instance;',
      _authSdkImport: "import 'package:google_sign_in/google_sign_in.dart';",
      _coreImport: "import 'package:firebase_core/firebase_core.dart';",
      _clearUser: 'db.clearScope(StoreScope.user);',
      _runAdapter: 'adapter.signInWithProvider();',
      _credential: 'auth.signInWithCredential(c);',
      _signOut: 'backend.signOut();',
      _showSheet: 'final open = showAccountSheet;',
      _sheetWidget: 'final build = AccountSheet.new;',
    };
    for (final MapEntry(key: pattern, value: line) in planted.entries) {
      expect(pattern.hasMatch(_code(line)), isTrue, reason: line);
      expect(pattern.hasMatch(_code('// $line')), isFalse, reason: line);
      expect(pattern.hasMatch(_code('  // $line')), isFalse, reason: line);
    }
    expect(
      _clearUser.hasMatch(
        _code("f('https://x'); db.clearScope(StoreScope.user);"),
      ),
      isTrue,
      reason: 'a URL in a string does not hide the rest of the line',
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
