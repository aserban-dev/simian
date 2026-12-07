import 'dart:async';

import 'package:fake_async/fake_async.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/auth/sign_in_method.dart';
import 'package:simian/core/auth/user_session.dart';
import 'package:simian/core/integrations/auth/firebase_auth_backend.dart';
import 'package:simian/core/integrations/firebase_core/firebase_core_adapter.dart';
import 'package:simian/core/integrations/integration_gate.dart';
import 'package:simian/core/store/app_database.dart';

import '../../features/browse_fakes.dart';
import 'auth_fakes.dart';

/// Every auth row approved, so only the switches decide.
const _approved = {
  'firebase',
  'firebase_auth',
  'google_sign_in',
  'facebook_login',
  'sign_in_with_apple',
};

IntegrationGate _gate(Map<String, bool> switches, {Set<String>? approved}) =>
    IntegrationGate(switches, approved: approved ?? _approved);

Future<void> _settle() => Future<void>.delayed(Duration.zero);

void main() {
  group('AC-5 method order and platform rules', () {
    bool all(SignInMethod _) => true;

    test('Android never lists Apple', () {
      expect(signInMethodsFor(TargetPlatform.android, all), [
        SignInMethod.google,
        SignInMethod.facebook,
      ]);
    });

    test('iOS lists Apple first', () {
      expect(signInMethodsFor(TargetPlatform.iOS, all), [
        SignInMethod.apple,
        SignInMethod.google,
        SignInMethod.facebook,
      ]);
    });

    test('iOS lists Google only when Apple is also available', () {
      expect(
        signInMethodsFor(TargetPlatform.iOS, (m) => m != SignInMethod.apple),
        isEmpty,
      );
      expect(
        signInMethodsFor(
          TargetPlatform.iOS,
          (m) => m == SignInMethod.apple || m == SignInMethod.google,
        ),
        [SignInMethod.apple, SignInMethod.google],
      );
    });
  });

  group('AC-3 gated adapters', () {
    ProviderContainer container(
      IntegrationGate gate, {
      TargetPlatform platform = TargetPlatform.android,
      AuthBackend? backend,
    }) {
      final b = backend ?? FakeAuthBackend();
      final c = ProviderContainer(
        overrides: [
          integrationGateProvider.overrideWithValue(gate),
          authBackendProvider.overrideWithValue(b),
          targetPlatformProvider.overrideWithValue(platform),
          signInAdapterFactoriesProvider.overrideWithValue({
            SignInMethod.google: () =>
                FakeSignInAdapter(SignInMethod.google, FakeAuthBackend()),
          }),
        ],
      );
      addTearDown(c.dispose);
      return c;
    }

    test('Google is listed when its key is on for approved rows', () {
      final c = container(
        _gate({'auth.enabled': true, 'auth.providers.google': true}),
      );
      expect(c.read(availableSignInMethodsProvider), [SignInMethod.google]);
    });

    test('a disabled provider is absent', () {
      final c = container(
        _gate({'auth.enabled': true, 'auth.providers.google': false}),
      );
      expect(c.read(availableSignInMethodsProvider), isEmpty);
    });

    test('an unapproved provider is absent although switched on', () {
      final c = container(
        _gate({
          'auth.enabled': true,
          'auth.providers.google': true,
        }, approved: _approved.difference({'google_sign_in'})),
      );
      expect(c.read(availableSignInMethodsProvider), isEmpty);
    });

    test('a method without an adapter is absent (Facebook, story 4-6)', () {
      final c = container(
        _gate({'auth.enabled': true, 'auth.providers.facebook': true}),
      );
      expect(c.read(availableSignInMethodsProvider), isEmpty);
    });

    test('AC-5 on iOS, Google is absent while Apple has no adapter', () {
      final c = container(
        _gate({
          'auth.enabled': true,
          'auth.providers.google': true,
          'auth.providers.apple': true,
        }),
        platform: TargetPlatform.iOS,
      );
      expect(c.read(availableSignInMethodsProvider), isEmpty);
    });

    test('AC-3 no backend means no methods', () {
      final c = ProviderContainer(
        overrides: [
          integrationGateProvider.overrideWithValue(
            _gate({'auth.enabled': true, 'auth.providers.google': true}),
          ),
          authBackendProvider.overrideWithValue(null),
        ],
      );
      addTearDown(c.dispose);
      expect(c.read(availableSignInMethodsProvider), isEmpty);
    });
  });

  group('AC-6 auth off: guest only, no Firebase call', () {
    test('the flavor defaults never start Firebase or a backend', () async {
      var inits = 0;
      final c = ProviderContainer(
        overrides: [
          ...fakeOverrides(FakeApiAdapter(defaultHandler), FakeCacheManager()),
          firebaseInitializerProvider.overrideWithValue(() async => inits++),
        ],
      );
      addTearDown(c.dispose);
      expect(await c.read(firebaseReadyProvider.future), isFalse);
      expect(c.read(authBackendProvider), isNull);
      expect(c.read(userSessionProvider), SessionStatus.guest);
      expect(
        await c.read(userSessionProvider.notifier).idToken(),
        isNull,
        reason: 'a guest has no token',
      );
      expect(inits, 0);
    });

    test('Firebase starts once when the gate enables firebase_core', () async {
      var inits = 0;
      final c = ProviderContainer(
        overrides: [
          integrationGateProvider.overrideWithValue(
            _gate({'auth.enabled': true}),
          ),
          firebaseInitializerProvider.overrideWithValue(() async => inits++),
        ],
      );
      addTearDown(c.dispose);
      expect(await c.read(firebaseReadyProvider.future), isTrue);
      expect(inits, 1);
    });

    ProviderContainer ready(Map<String, bool> switches) {
      final c = ProviderContainer(
        overrides: [
          integrationGateProvider.overrideWithValue(_gate(switches)),
          firebaseInitializerProvider.overrideWithValue(() async {}),
          authBackendFactoryProvider.overrideWithValue(FakeAuthBackend.new),
        ],
      );
      addTearDown(c.dispose);
      return c;
    }

    test('auth.enabled off keeps no backend although Firebase runs for push '
        'and Google is on', () async {
      final c = ready({'push.enabled': true, 'auth.providers.google': true});
      expect(await c.read(firebaseReadyProvider.future), isTrue);
      expect(c.read(authBackendProvider), isNull);
      expect(c.read(availableSignInMethodsProvider), isEmpty);
    });

    test('auth.enabled on with Firebase ready builds the backend', () async {
      final c = ready({'auth.enabled': true});
      expect(await c.read(firebaseReadyProvider.future), isTrue);
      expect(c.read(authBackendProvider), isA<FakeAuthBackend>());
    });

    test('AC-6 a Firebase start that hangs fails closed after '
        'firebaseStartTimeout (C-8)', () {
      fakeAsync((async) {
        final c = ProviderContainer(
          overrides: [
            integrationGateProvider.overrideWithValue(
              _gate({'auth.enabled': true}),
            ),
            firebaseInitializerProvider.overrideWithValue(
              () => Completer<void>().future,
            ),
          ],
        );
        addTearDown(c.dispose);
        bool? ready;
        unawaited(c.read(firebaseReadyProvider.future).then((r) => ready = r));
        async.elapse(firebaseStartTimeout - const Duration(milliseconds: 1));
        expect(ready, isNull);
        async.elapse(const Duration(milliseconds: 1));
        expect(ready, isFalse);
        expect(c.read(authBackendProvider), isNull);
      });
    });

    test('a failed Firebase start fails closed (C-8)', () async {
      final c = ProviderContainer(
        overrides: [
          integrationGateProvider.overrideWithValue(
            _gate({'auth.enabled': true}),
          ),
          firebaseInitializerProvider.overrideWithValue(
            () async => throw StateError('no google-services.json'),
          ),
        ],
      );
      addTearDown(c.dispose);
      expect(await c.read(firebaseReadyProvider.future), isFalse);
      expect(c.read(authBackendProvider), isNull);
    });
  });

  group('UserSession', () {
    late FakeAuthBackend backend;
    late FakeSignInAdapter google;
    late AppDatabase db;
    late ProviderContainer c;

    setUp(() {
      backend = FakeAuthBackend();
      google = FakeSignInAdapter(SignInMethod.google, backend);
      db = memoryDatabase();
      c = ProviderContainer(
        overrides: [
          ...authOverrides(backend, [google]),
          appDatabaseProvider.overrideWithValue(db),
        ],
      );
      c.listen(userSessionProvider, (_, _) {});
    });

    tearDown(() async {
      c.dispose();
      await db.close();
    });

    test('AC-3 success signs in', () async {
      final outcome = await c
          .read(userSessionProvider.notifier)
          .signIn(SignInMethod.google);
      expect(outcome, SignInOutcome.success);
      expect(c.read(userSessionProvider), SessionStatus.signedIn);
      expect(google.calls, 1);
    });

    test('AC-3 cancel and failure leave a guest', () async {
      google.outcome = SignInOutcome.cancelled;
      final s = c.read(userSessionProvider.notifier);
      expect(await s.signIn(SignInMethod.google), SignInOutcome.cancelled);
      google.outcome = SignInOutcome.failed;
      expect(await s.signIn(SignInMethod.google), SignInOutcome.failed);
      google.error = StateError('boom');
      expect(await s.signIn(SignInMethod.google), SignInOutcome.failed);
      expect(c.read(userSessionProvider), SessionStatus.guest);
    });

    test('AC-3 a method without an adapter fails', () async {
      expect(
        await c.read(userSessionProvider.notifier).signIn(SignInMethod.apple),
        SignInOutcome.failed,
      );
    });

    test('follows the backend state', () async {
      backend.setSignedIn(true);
      await _settle();
      expect(c.read(userSessionProvider), SessionStatus.signedIn);
      backend.setSignedIn(false);
      await _settle();
      expect(c.read(userSessionProvider), SessionStatus.guest);
    });

    test('AC-6 a backend sign-out clears only the user scope', () async {
      await c.read(userSessionProvider.notifier).signIn(SignInMethod.google);
      await _settle();
      await db
          .into(db.userEntries)
          .insert(UserEntriesCompanion.insert(key: 'k', value: 'v'));
      await db
          .into(db.configEntries)
          .insert(ConfigEntriesCompanion.insert(key: 'k', value: 'v'));

      backend.setSignedIn(false);
      await _settle();
      await _settle();

      expect(c.read(userSessionProvider), SessionStatus.guest);
      expect(await db.select(db.userEntries).get(), isEmpty);
      expect(await db.select(db.configEntries).get(), hasLength(1));
    });

    test('AC-6 a token read that hangs gives no token after idTokenTimeout '
        '(C-8)', () async {
      await c.read(userSessionProvider.notifier).signIn(SignInMethod.google);
      expect(c.read(userSessionProvider), SessionStatus.signedIn);
      fakeAsync((async) {
        backend.tokenHangs = true;
        var done = false;
        String? token = 'unset';
        unawaited(
          c.read(userSessionProvider.notifier).idToken().then((t) {
            token = t;
            done = true;
          }),
        );
        async.elapse(idTokenTimeout - const Duration(milliseconds: 1));
        expect(done, isFalse);
        async.elapse(const Duration(milliseconds: 1));
        expect(done, isTrue);
        expect(token, isNull);
        expect(backend.signOutCalls, 0, reason: 'a timeout ends no session');
        expect(c.read(userSessionProvider), SessionStatus.signedIn);
      });
    });

    test('AC-6 a forced refresh that hangs gives no token after '
        'idTokenTimeout (C-8)', () async {
      await c.read(userSessionProvider.notifier).signIn(SignInMethod.google);
      fakeAsync((async) {
        backend.tokenHangs = true;
        var done = false;
        String? token = 'unset';
        unawaited(
          c.read(userSessionProvider.notifier).idToken(forceRefresh: true).then(
            (t) {
              token = t;
              done = true;
            },
          ),
        );
        async.elapse(idTokenTimeout - const Duration(milliseconds: 1));
        expect(done, isFalse);
        async.elapse(const Duration(milliseconds: 1));
        expect(done, isTrue);
        expect(token, isNull);
        expect(c.read(userSessionProvider), SessionStatus.signedIn);
      });
    });

    test('AC-6 expire signs out, clears only the user scope', () async {
      await c.read(userSessionProvider.notifier).signIn(SignInMethod.google);
      await db
          .into(db.userEntries)
          .insert(UserEntriesCompanion.insert(key: 'k', value: 'v'));
      await db
          .into(db.configEntries)
          .insert(ConfigEntriesCompanion.insert(key: 'k', value: 'v'));

      await c.read(userSessionProvider.notifier).expire();

      expect(backend.signOutCalls, 1);
      expect(c.read(userSessionProvider), SessionStatus.guest);
      expect(await db.select(db.userEntries).get(), isEmpty);
      expect(await db.select(db.configEntries).get(), hasLength(1));
    });
  });
}
