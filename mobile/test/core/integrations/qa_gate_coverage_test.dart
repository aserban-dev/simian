import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/api/simian_client.dart';
import 'package:simian/core/config/app_config.dart';
import 'package:simian/core/config/client_config_repository.dart';
import 'package:simian/core/config/flavor_defaults.dart';
import 'package:simian/core/integrations/approvals.g.dart';
import 'package:simian/core/integrations/integration_gate.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/cache_then_network.dart';

import 'package:simian_api/simian_api.dart';

import '../../features/browse_fakes.dart';

/// The (key, adapter) pairs whose default is on although a row of the
/// adapter is not approved: the AC-2 guard, applied to any inputs.
List<String> _unapprovedDefaults(
  Map<String, bool> defaults,
  Set<String> approved,
  Map<String, List<String>> rows,
  Map<String, List<String>> keys,
) => [
  for (final MapEntry(:key, :value) in defaults.entries)
    if (value)
      for (final adapter in keys[key] ?? const <String>[])
        if (!approved.containsAll(rows[adapter] ?? const ['<no rows>']))
          '$key $adapter',
];

Map<String, Object> _config({required bool push}) => {
  'auth': {
    'enabled': false,
    'providers': {'google': false, 'facebook': false, 'apple': false},
  },
  'maps': {'enabled': false},
  'push': {'enabled': push},
  'tips': {'enabled': false},
  'reviews': {'write_enabled': false},
  'images': {'enabled': false},
  'integrity': {'enabled': false},
  'ratelimit': {
    'user_per_minute': 120,
    'user_burst': 20,
    'orders_per_minute': 10,
    'reviews_per_minute': 5,
  },
};

ProviderContainer _container(AppDatabase db, FakeApiAdapter adapter) {
  final dio = Dio(BaseOptions(baseUrl: 'https://api.test'))
    ..httpClientAdapter = adapter;
  return ProviderContainer(
    overrides: [
      appConfigProvider.overrideWithValue(
        AppConfig(
          env: AppEnv.dev,
          apiBaseUrl: Uri.parse('https://api.test'),
          cdnBaseUrl: Uri.parse('https://cdn.test'),
        ),
      ),
      cacheStoreProvider.overrideWithValue(CacheStore(db)),
      clockProvider.overrideWithValue(() => fixedNow),
      defaultApiProvider.overrideWithValue(SimianApi(dio: dio).getDefaultApi()),
    ],
  );
}

void main() {
  group('AC-2 compiled default guard', () {
    test('AC-2 the committed flavor defaults have no unapproved key on', () {
      for (final env in AppEnv.values) {
        expect(
          _unapprovedDefaults(
            flavorDefaults(env),
            approvedRows,
            adapterRows,
            keyAdapters,
          ),
          isEmpty,
          reason: '$env',
        );
      }
    });

    test('AC-2 a default of true for an unapproved adapter is detected', () {
      final bad = {...flavorDefaults(AppEnv.prod), 'push.enabled': true};
      expect(_unapprovedDefaults(bad, {'firebase'}, adapterRows, keyAdapters), [
        'push.enabled push',
      ]);
      expect(
        _unapprovedDefaults(bad, {'firebase', 'fcm'}, adapterRows, keyAdapters),
        isEmpty,
      );
    });

    test('AC-2 the gate over each flavor default enables no adapter', () {
      for (final env in AppEnv.values) {
        final gate = IntegrationGate(flavorDefaults(env));
        for (final a in Adapter.values) {
          expect(gate.enabled(a), isFalse, reason: '$env ${a.key}');
        }
      }
    });

    test(
      'AC-2 an approved adapter whose compiled default is on is enabled',
      () {
        final gate = IntegrationGate(
          {...flavorDefaults(AppEnv.dev), 'maps.enabled': true},
          approved: {'google_maps_sdk'},
        );
        expect(gate.enabled(Adapter.maps), isTrue);
        expect(gate.enabled(Adapter.push), isFalse);
      },
    );
  });

  group('AC-3 /config cache', () {
    late AppDatabase db;
    setUp(() => db = memoryDatabase());
    tearDown(() => db.close());

    test('AC-3 the config cache lives in the catalogue scope', () async {
      expect(AppDatabase.tableScopes['cache_entries'], StoreScope.catalogue);
      final store = CacheStore(db);
      await store.put(configCacheKey, '{"push.enabled":true}', fixedNow);

      await db.clearScope(StoreScope.user);
      expect(await store.read(configCacheKey), isNotNull);

      await db.clearScope(StoreScope.catalogue);
      expect(await store.read(configCacheKey), isNull);
    });

    test('AC-3 the TTL is five minutes', () {
      expect(configTtl, const Duration(minutes: 5));
    });

    test(
      'AC-3 with no cache and no /config the gate uses the flavor defaults',
      () async {
        final c = _container(
          db,
          FakeApiAdapter(
            (_) => throw DioException.connectionError(
              requestOptions: RequestOptions(),
              reason: 'offline',
            ),
          ),
        );
        addTearDown(c.dispose);
        // Before /config is read.
        expect(
          c.read(integrationGateProvider).switches,
          flavorDefaults(AppEnv.dev),
        );
        final switches = await c.read(clientSwitchesProvider.future);
        expect(switches, flavorDefaults(AppEnv.dev));
        expect(
          c.read(integrationGateProvider).switches,
          flavorDefaults(AppEnv.dev),
        );
      },
    );

    test('AC-3 a fetched /config replaces the defaults in the gate', () async {
      final c = _container(
        db,
        FakeApiAdapter((_) => (status: 200, body: _config(push: true))),
      );
      addTearDown(c.dispose);
      await c.read(clientSwitchesProvider.future);
      final gate = c.read(integrationGateProvider);
      expect(gate.switches['push.enabled'], isTrue);
      expect(gate.switches['reviews.write_enabled'], isFalse);
      // Switched on, but no register row is approved: still off (AC-2).
      expect(gate.enabled(Adapter.push), isFalse);
      expect(await CacheStore(db).read(configCacheKey), isNotNull);
    });
  });
}
