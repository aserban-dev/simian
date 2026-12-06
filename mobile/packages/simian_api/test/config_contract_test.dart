// Hand-written; kept by .openapi-generator-ignore. Covers story 2-1 AC-1
// (the generated client decodes GET /config, and its JSON key paths are
// exactly the AD-15 client family plus the ratelimit.* limit keys) and
// AC-3 (the regenerated output carries the /config operation and models).
// Story 2-1 AC-2 (GET /config stays pending) is in
// backend/crates/api/tests/contract_config.rs.
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:built_value/serializer.dart';
import 'package:dio/dio.dart';
import 'package:simian_api/simian_api.dart';
import 'package:test/test.dart';

T decode<T>(Map<String, dynamic> json) => standardSerializers.deserializeWith(
      standardSerializers.serializerForType(T)! as Serializer<T>,
      json,
    ) as T;

Map<String, dynamic> roundTrip<T>(T value) => jsonDecode(jsonEncode(
      standardSerializers.serializeWith(
        standardSerializers.serializerForType(T)! as Serializer<T>,
        value,
      ),
    )) as Map<String, dynamic>;

/// The AD-15 client keys (ADR 0040) and the AD-14 limit keys.
const clientKeys = {
  'auth.enabled',
  'auth.providers.google',
  'auth.providers.facebook',
  'auth.providers.apple',
  'maps.enabled',
  'push.enabled',
  'tips.enabled',
  'reviews.write_enabled',
  'images.enabled',
  'integrity.enabled',
  'ratelimit.user_per_minute',
  'ratelimit.user_burst',
  'ratelimit.orders_per_minute',
  'ratelimit.reviews_per_minute',
};

Set<String> leafPaths(Map<String, dynamic> json, [String prefix = '']) => {
      for (final e in json.entries)
        ...(e.value is Map<String, dynamic>
            ? leafPaths(e.value as Map<String, dynamic>, '$prefix${e.key}.')
            : {'$prefix${e.key}'}),
    };

Map<String, dynamic> fullConfig() => {
      'auth': {
        'enabled': true,
        'providers': {'google': true, 'facebook': false, 'apple': true},
      },
      'maps': {'enabled': true},
      'push': {'enabled': false},
      'tips': {'enabled': true},
      'reviews': {'write_enabled': true},
      'images': {'enabled': true},
      'integrity': {'enabled': false},
      'ratelimit': {
        'user_per_minute': 120,
        'user_burst': 30,
        'orders_per_minute': 10,
        'reviews_per_minute': 5,
      },
    };

/// The schemas story 2-1 adds; each must be generated, not hand-written.
const configModels = [
  'client_config',
  'auth_config',
  'auth_providers',
  'feature_switch',
  'reviews_config',
  'rate_limits',
];

void main() {
  group('story 2-1', _story21);
}

void _story21() {
  test('AC-2 AC-3 the regenerated manifest lists every /config model and doc',
      () {
    // Run from mobile/packages/simian_api (paths are relative to the package).
    final manifest = File('.openapi-generator/FILES')
        .readAsLinesSync()
        .map((l) => l.trim())
        .toSet();
    for (final model in configModels) {
      final source = 'lib/src/model/$model.dart';
      expect(manifest, contains(source));
      expect(File(source).existsSync(), isTrue, reason: source);
      expect(File(source.replaceFirst('.dart', '.g.dart')).existsSync(), isTrue,
          reason: 'build_runner output of $source');
      final doc =
          'doc/${model.split('_').map((w) => w[0].toUpperCase() + w.substring(1)).join()}.md';
      expect(manifest, contains(doc));
    }
  });

  test('AC-2 AC-3 the generated DefaultApi has getConfig on GET /config', () {
    final api = File('lib/src/api/default_api.dart').readAsStringSync();
    expect(api, contains('getConfig('));
    expect(api, contains("r'/config'"));
    expect(api, contains("'secure': <Map<String, String>>[]"));
  });

  test('AC-1 the generated client has the getConfig operation', () {
    // Fails to compile if GET /config is missing from the contract.
    final Future<Object?> Function() op = SimianApi().getDefaultApi().getConfig;
    expect(op, isNotNull);
  });

  test('AC-1 full /config decodes and its key paths are the AD-15 set', () {
    final json = fullConfig();
    expect(leafPaths(json), clientKeys);
    final config = decode<ClientConfig>(json);
    expect(config.auth.enabled, isTrue);
    expect(config.auth.providers.facebook, isFalse);
    expect(config.auth.providers.apple, isTrue);
    expect(config.reviews.writeEnabled, isTrue);
    expect(config.integrity.enabled, isFalse);
    expect(config.ratelimit.reviewsPerMinute, 5);
    final encoded = roundTrip<ClientConfig>(config);
    expect(leafPaths(encoded), clientKeys);
    expect(encoded, json);
  });

  test('AC-1 a /config body without a required key fails to decode', () {
    final json = fullConfig()..remove('tips');
    expect(
        () => decode<ClientConfig>(json), throwsA(isA<DeserializationError>()));
  });

  test('AC-1 getConfig is a public GET /config that decodes ClientConfig',
      () async {
    final adapter = _StubAdapter(200, jsonEncode(fullConfig()));
    final api = SimianApi(basePathOverride: 'http://api.test')
      ..dio.httpClientAdapter = adapter
      // A token is set, but a public operation must not send it.
      ..setBearerAuth('bearer', 'not-a-real-token');
    final response = await api.getDefaultApi().getConfig();
    final request = adapter.requests.single;
    expect(request.method, 'GET');
    expect(request.uri.path, '/config');
    expect(request.headers.keys.map((k) => k.toLowerCase()),
        isNot(contains('authorization')));
    expect(response.data, decode<ClientConfig>(fullConfig()));
  });

  test('AC-1 a /config body with a null flag fails to decode', () {
    // Through jsonDecode, as a wire body, so the nested map is dynamic.
    final json = jsonDecode(jsonEncode(fullConfig())) as Map<String, dynamic>;
    (json['maps'] as Map<String, dynamic>)['enabled'] = null;
    expect(
        () => decode<ClientConfig>(json), throwsA(isA<DeserializationError>()));
  });

  test('AC-1 a /config body without a ratelimit key fails to decode', () {
    final json = fullConfig();
    (json['ratelimit'] as Map<String, dynamic>).remove('user_burst');
    expect(
        () => decode<ClientConfig>(json), throwsA(isA<DeserializationError>()));
  });

  test('AC-1 a /config body without a nested key fails to decode', () {
    final json = fullConfig();
    (json['auth']['providers'] as Map<String, dynamic>).remove('apple');
    expect(
        () => decode<ClientConfig>(json), throwsA(isA<DeserializationError>()));
  });
}

/// Answers every request with one canned JSON response and records it;
/// no network (T-3).
class _StubAdapter implements HttpClientAdapter {
  _StubAdapter(this.status, this.body);

  final int status;
  final String body;
  final requests = <RequestOptions>[];

  @override
  Future<ResponseBody> fetch(RequestOptions options,
      Stream<Uint8List>? requestStream, Future<void>? cancelFuture) async {
    requests.add(options);
    return ResponseBody.fromString(body, status, headers: {
      Headers.contentTypeHeader: [Headers.jsonContentType],
    });
  }

  @override
  void close({bool force = false}) {}
}
