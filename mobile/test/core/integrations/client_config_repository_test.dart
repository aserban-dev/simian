import 'dart:convert';

import 'package:dio/dio.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/config/app_config.dart';
import 'package:simian/core/config/client_config_repository.dart';
import 'package:simian/core/config/flavor_defaults.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/cache_then_network.dart';
import 'package:simian_api/simian_api.dart';

import '../../features/browse_fakes.dart';

Map<String, Object> _config({bool push = true}) => {
  'auth': {
    'enabled': false,
    'providers': {'google': false, 'facebook': false, 'apple': false},
  },
  'maps': {'enabled': false},
  'push': {'enabled': push},
  'tips': {'enabled': false},
  'reviews': {'write_enabled': true},
  'images': {'enabled': false},
  'integrity': {'enabled': false},
  'ratelimit': {
    'user_per_minute': 120,
    'user_burst': 20,
    'orders_per_minute': 10,
    'reviews_per_minute': 5,
  },
};

void main() {
  late AppDatabase db;
  late CacheStore store;
  setUp(() {
    db = memoryDatabase();
    store = CacheStore(db);
  });
  tearDown(() => db.close());

  final defaults = flavorDefaults(AppEnv.dev);

  (ClientConfigRepository, FakeApiAdapter) repo({
    bool fail = false,
    bool push = true,
  }) {
    final adapter = FakeApiAdapter(
      (_) => fail
          ? throw DioException.connectionError(
              requestOptions: RequestOptions(),
              reason: 'offline',
            )
          : (status: 200, body: _config(push: push)),
    );
    final dio = Dio(BaseOptions(baseUrl: 'https://api.test'))
      ..httpClientAdapter = adapter;
    final api = SimianApi(dio: dio).getDefaultApi();
    return (
      ClientConfigRepository(api, store, () => fixedNow, defaults),
      adapter,
    );
  }

  test('AC-3 no cache and a failed fetch gives the flavor defaults', () async {
    final (r, _) = repo(fail: true);
    expect(await r.switches().toList(), [defaults]);
  });

  test('AC-3 no cache fetches, flattens and caches the switches', () async {
    final (r, adapter) = repo();
    final values = await r.switches().toList();
    expect(values, hasLength(1));
    expect(values.single['push.enabled'], isTrue);
    expect(values.single['auth.providers.google'], isFalse);
    expect(values.single['reviews.write_enabled'], isTrue);
    expect(values.single.keys, isNot(contains('ratelimit.user_burst')));
    expect(adapter.requests.single.path, '/config');
    expect((await store.read(configCacheKey))!.fetchedAt, fixedNow);
  });

  test('AC-3 a fresh cache (< 5 min) is used without a fetch', () async {
    await store.put(
      configCacheKey,
      jsonEncode({'push.enabled': false}),
      fixedNow.subtract(const Duration(minutes: 4, seconds: 59)),
    );
    final (r, adapter) = repo();
    expect(await r.switches().toList(), [
      {'push.enabled': false},
    ]);
    expect(adapter.requests, isEmpty);
  });

  test('AC-3 a stale cache (>= 5 min) emits cached, then fetched', () async {
    await store.put(
      configCacheKey,
      jsonEncode({'push.enabled': false}),
      fixedNow.subtract(configTtl),
    );
    final (r, adapter) = repo();
    final values = await r.switches().toList();
    expect(values.first, {'push.enabled': false});
    expect(values.last['push.enabled'], isTrue);
    expect(adapter.requests, hasLength(1));
  });

  test('AC-3 a stale cache and a failed fetch keep the cached value', () async {
    await store.put(
      configCacheKey,
      jsonEncode({'push.enabled': true}),
      fixedNow.subtract(const Duration(hours: 1)),
    );
    final (r, _) = repo(fail: true);
    expect(await r.switches().toList(), [
      {'push.enabled': true},
    ]);
  });

  test(
    'AC-3 an unreadable cache and a failed fetch fall back to defaults',
    () async {
      await store.put(configCacheKey, 'not json', fixedNow);
      final (r, _) = repo(fail: true);
      expect(await r.switches().toList(), [defaults]);
    },
  );
}
