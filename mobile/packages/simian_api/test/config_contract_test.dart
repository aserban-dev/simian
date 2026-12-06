// Hand-written; kept by .openapi-generator-ignore. Covers story 2-1 AC-1:
// the generated client decodes GET /config, and its JSON key paths are
// exactly the AD-15 client family plus the ratelimit.* limit keys.
import 'dart:convert';

import 'package:built_value/serializer.dart';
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

void main() {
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

  test('AC-1 a /config body without a nested key fails to decode', () {
    final json = fullConfig();
    (json['auth']['providers'] as Map<String, dynamic>).remove('apple');
    expect(
        () => decode<ClientConfig>(json), throwsA(isA<DeserializationError>()));
  });
}
