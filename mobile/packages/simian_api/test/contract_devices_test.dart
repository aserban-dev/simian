// Hand-written; kept by .openapi-generator-ignore. Covers story 7-1 AC-1..AC-3 (AC-4 is this suite passing).
import 'dart:convert';
import 'dart:io';

import 'package:built_value/serializer.dart';
import 'package:simian_api/simian_api.dart';
import 'package:test/test.dart';

DeviceToken decodeToken(Object? json) => standardSerializers.deserializeWith(
      DeviceToken.serializer,
      json,
    )!;

Object? encodeToken(DeviceToken value) => jsonDecode(jsonEncode(
      standardSerializers.serializeWith(DeviceToken.serializer, value),
    ));

void main() {
  final source = File('lib/src/api/default_api.dart').readAsStringSync();

  String op(String name) {
    final start = source.indexOf('> $name(');
    expect(start, isNonNegative, reason: '$name missing');
    final end = source.indexOf('Future<', start + 1);
    return source.substring(start, end < 0 ? source.length : end);
  }

  test('AC-2 DeviceToken round-trips as exactly {token}', () {
    final json = <String, dynamic>{'token': 'fcm-abc:123'};
    final token = decodeToken(json);
    expect(token.token, 'fcm-abc:123');
    expect(encodeToken(token), json);
    final built = DeviceToken((b) => b..token = 'x');
    expect(encodeToken(built), {'token': 'x'});
  });

  test('AC-2 DeviceToken requires token', () {
    expect(() => decodeToken(<String, dynamic>{}),
        throwsA(isA<DeserializationError>()));
  });

  test('AC-1 AC-3 registerDevice and unregisterDevice POST a DeviceToken body',
      () {
    const paths = {
      'registerDevice': "r'/me/devices'",
      'unregisterDevice': "r'/me/devices/unregister'",
    };
    for (final name in paths.keys) {
      final path = paths[name]!;
      final body = op(name);
      expect(body, contains("method: r'POST'"), reason: name);
      expect(body, contains('final _path = $path;'), reason: name);
      expect(body, contains('DeviceToken'), reason: name);
      expect(body, contains('_bodyData'), reason: name);
      expect(body, contains("'name': 'bearerAuth'"), reason: name);
      expect(body, contains("'name': 'appCheck'"), reason: name);
    }
    expect(source, contains('Future<Response<void>> registerDevice('));
    expect(source, contains('Future<Response<void>> unregisterDevice('));
  });

  test('AC-1 the token never enters a URL parameter', () {
    for (final name in ['registerDevice', 'unregisterDevice']) {
      final body = op(name);
      final signature = body.substring(0, body.indexOf('}) async'));
      expect(signature, isNot(contains('String token')), reason: name);
      expect(signature, contains('required DeviceToken deviceToken'),
          reason: name);
      final pathLine =
          RegExp(r'final _path = ([^;]*);').firstMatch(body)!.group(1)!;
      expect(pathLine.toLowerCase(), isNot(contains('token')), reason: name);
      expect(pathLine, isNot(contains('replaceAll')), reason: name);
    }
  });
}
