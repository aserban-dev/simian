import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/api/simian_client.dart';
import 'package:simian/core/auth/auth_interceptor.dart';
import 'package:simian/core/auth/sign_in_method.dart';
import 'package:simian/core/auth/user_session.dart';
import 'package:simian/core/store/app_database.dart';

import '../../features/browse_fakes.dart';
import 'auth_fakes.dart';

const _bearer = {
  'secure': [
    {'type': 'http', 'scheme': 'bearer', 'name': 'bearerAuth'},
  ],
};

FakeResponse _problem(String code) =>
    (status: 401, body: {'type': 'about:blank', 'status': 401, 'code': code});

void main() {
  late FakeAuthBackend backend;
  late AppDatabase db;
  late ProviderContainer c;
  late List<FakeResponse> answers;
  late FakeApiAdapter adapter;
  late Dio dio;

  setUp(() async {
    backend = FakeAuthBackend();
    db = memoryDatabase();
    answers = [];
    adapter = FakeApiAdapter(
      (r) => answers.isEmpty ? (status: 200, body: {}) : answers.removeAt(0),
    );
    c = ProviderContainer(
      overrides: [
        ...fakeOverrides(adapter, FakeCacheManager(), db: db),
        ...authOverrides(backend, [
          FakeSignInAdapter(SignInMethod.google, backend),
        ]),
      ],
    );
    c.listen(userSessionProvider, (_, _) {});
    c.read(defaultApiProvider); // installs the interceptors
    dio = c.read(dioProvider);
    await c.read(userSessionProvider.notifier).signIn(SignInMethod.google);
    await db
        .into(db.userEntries)
        .insert(UserEntriesCompanion.insert(key: 'k', value: 'v'));
  });

  tearDown(() async {
    c.dispose();
    await db.close();
  });

  String? auth(int i) =>
      adapter.requests[i].headers['Authorization'] as String?;

  test('defaultApiProvider installs the interceptor once', () {
    c.read(defaultApiProvider);
    expect(dio.interceptors.whereType<AuthInterceptor>(), hasLength(1));
  });

  test('AC-6 generated bearerAuth operations carry the token', () async {
    answers.add(_problem('not_found'));
    await expectLater(
      c.read(defaultApiProvider).getMe(),
      throwsA(isA<DioException>()),
    );
    expect(AuthInterceptor.isBearerOperation(adapter.requests.single), isTrue);
    expect(auth(0), 'Bearer token-1');
  });

  test('AC-6 public operations never carry Authorization', () async {
    answers.add((status: 200, body: categoriesJson()));
    await c.read(defaultApiProvider).listCategories(lang: 'en');
    expect(AuthInterceptor.isBearerOperation(adapter.requests.single), isFalse);
    expect(adapter.requests.single.headers.containsKey('Authorization'), false);

    await dio.get<Object?>(
      '/x',
      options: Options(headers: {'Authorization': 'Bearer leaked'}),
    );
    expect(adapter.requests.last.headers.containsKey('Authorization'), false);
  });

  test('AC-6 a guest sends no Authorization on a bearer call', () async {
    await c.read(userSessionProvider.notifier).expire();
    await dio.get<Object?>('/me', options: Options(extra: _bearer));
    expect(adapter.requests.last.headers.containsKey('Authorization'), false);
  });

  test(
    'AC-6 a 401 unauthenticated that persists expires the session',
    () async {
      answers
        ..add(_problem('unauthenticated'))
        ..add(_problem('unauthenticated'));
      await expectLater(
        dio.get<Object?>('/me', options: Options(extra: _bearer)),
        throwsA(
          isA<DioException>().having(
            (e) => e.response?.statusCode,
            'status',
            401,
          ),
        ),
      );
      expect(adapter.requests, hasLength(2), reason: 'one retry');
      expect(backend.refreshCalls, 1, reason: 'one forced refresh');
      expect(auth(0), 'Bearer token-1');
      expect(auth(1), 'Bearer token-2');
      expect(backend.signOutCalls, 1);
      expect(c.read(userSessionProvider), SessionStatus.guest);
      expect(await db.select(db.userEntries).get(), isEmpty);
    },
  );

  test('AC-6 a transient 401 returns the retry response', () async {
    answers
      ..add(_problem('unauthenticated'))
      ..add((status: 200, body: {'ok': true}));
    final r = await dio.get<Object?>('/me', options: Options(extra: _bearer));
    expect(r.data, {'ok': true});
    expect(adapter.requests, hasLength(2));
    expect(auth(1), 'Bearer token-2');
    expect(backend.signOutCalls, 0);
    expect(c.read(userSessionProvider), SessionStatus.signedIn);
    expect(await db.select(db.userEntries).get(), hasLength(1));
  });

  test('AC-6 a 401 integrity_required passes through untouched', () async {
    answers.add(_problem('integrity_required'));
    await expectLater(
      dio.get<Object?>('/me', options: Options(extra: _bearer)),
      throwsA(isA<DioException>()),
    );
    expect(adapter.requests, hasLength(1));
    expect(backend.refreshCalls, 0);
    expect(c.read(userSessionProvider), SessionStatus.signedIn);
    expect(await db.select(db.userEntries).get(), hasLength(1));
  });

  test('AC-6 a 401 on a public operation is not retried', () async {
    answers.add(_problem('unauthenticated'));
    await expectLater(dio.get<Object?>('/x'), throwsA(isA<DioException>()));
    expect(adapter.requests, hasLength(1));
    expect(c.read(userSessionProvider), SessionStatus.signedIn);
  });

  Future<void> expectKept() async {
    expect(backend.signOutCalls, 0);
    expect(c.read(userSessionProvider), SessionStatus.signedIn);
    expect(await db.select(db.userEntries).get(), hasLength(1));
  }

  for (final (name, second) in [
    ('a 500', (status: 500, body: <String, Object?>{})),
    ('a 401 integrity_required', _problem('integrity_required')),
  ]) {
    test('AC-6 a retry that fails with $name keeps the session', () async {
      answers
        ..add(_problem('unauthenticated'))
        ..add(second);
      await expectLater(
        dio.get<Object?>('/me', options: Options(extra: _bearer)),
        throwsA(isA<DioException>()),
      );
      expect(adapter.requests, hasLength(2));
      await expectKept();
    });
  }

  test(
    'AC-6 a forced refresh with no token neither retries nor clears',
    () async {
      backend.refreshGivesNull = true;
      answers.add(_problem('unauthenticated'));
      await expectLater(
        dio.get<Object?>('/me', options: Options(extra: _bearer)),
        throwsA(isA<DioException>()),
      );
      expect(adapter.requests, hasLength(1));
      await expectKept();
    },
  );

  test(
    'AC-6 a forced refresh that throws neither retries nor clears',
    () async {
      backend.refreshError = StateError('network');
      answers.add(_problem('unauthenticated'));
      await expectLater(
        dio.get<Object?>('/me', options: Options(extra: _bearer)),
        throwsA(isA<DioException>()),
      );
      expect(adapter.requests, hasLength(1));
      await expectKept();
    },
  );
}
