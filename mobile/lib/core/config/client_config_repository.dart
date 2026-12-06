import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../api/simian_client.dart';
import '../store/cache_then_network.dart';
import 'app_config.dart';
import 'flavor_defaults.dart';

/// How long a cached `/config` counts as fresh (story 2-6).
const configTtl = Duration(minutes: 5);

/// The `cache_entries` key of the cached switches.
const configCacheKey = 'config';

/// The boolean leaves of a `/config` JSON object, keyed by their dotted path
/// (`auth.providers.google`, `reviews.write_enabled`). Other values are
/// dropped.
Map<String, bool> flattenSwitches(Object? json, [String prefix = '']) {
  final out = <String, bool>{};
  if (json is Map) {
    json.forEach((k, v) {
      final path = prefix.isEmpty ? '$k' : '$prefix.$k';
      if (v is bool) {
        out[path] = v;
      } else if (v is Map) {
        out.addAll(flattenSwitches(v, path));
      }
    });
  }
  return out;
}

/// Reads the client switches from `GET /config` through the `catalogue`-scope
/// cache (AD-11, 5 min TTL).
class ClientConfigRepository {
  ClientConfigRepository(this._api, this._cache, this._now, this._defaults);

  final DefaultApi _api;
  final CacheStore _cache;
  final DateTime Function() _now;
  final Map<String, bool> _defaults;

  /// Emits the cached switches, then the fetched ones when the cache is
  /// missing or at least [configTtl] old. With nothing cached and a failed
  /// fetch it emits the flavor defaults; a failed fetch after a cached value
  /// keeps it.
  Stream<Map<String, bool>> switches() async* {
    var emitted = false;
    try {
      await for (final value in cacheThenNetwork<Map<String, bool>>(
        store: _cache,
        key: configCacheKey,
        fetch: _fetch,
        encode: jsonEncode,
        decode: (body) {
          final json = jsonDecode(body);
          if (json is! Map) throw const FormatException('config cache');
          return flattenSwitches(json);
        },
        now: _now,
        ttl: configTtl,
      )) {
        emitted = true;
        yield value;
      }
    } catch (_) {
      if (!emitted) yield _defaults;
    }
  }

  Future<Map<String, bool>> _fetch() async {
    final config = (await _api.getConfig()).data!;
    return flattenSwitches(
      standardSerializers.serializeWith(ClientConfig.serializer, config),
    );
  }
}

final clientConfigRepositoryProvider = Provider<ClientConfigRepository>(
  (ref) => ClientConfigRepository(
    ref.watch(defaultApiProvider),
    ref.watch(cacheStoreProvider),
    ref.watch(clockProvider),
    flavorDefaults(ref.watch(appConfigProvider).env),
  ),
);

/// The current client switches (cached `/config`, else flavor defaults).
final clientSwitchesProvider = StreamProvider<Map<String, bool>>(
  (ref) => ref.watch(clientConfigRepositoryProvider).switches(),
);
