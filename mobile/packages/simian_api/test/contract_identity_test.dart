// Hand-written; kept by .openapi-generator-ignore. Covers story 4-1 AC-1 and AC-2 (epics.md).
import 'dart:convert';
import 'dart:io';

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

void main() {
  test('AC-1 Me round-trips with null provider fields', () {
    final json = <String, dynamic>{
      'display_name': null,
      'email': null,
      'avatar_url': null,
      'language': 'es',
      'currency': 'GBP',
      'notifications_enabled': false,
    };
    final me = decode<Me>(json);
    expect(me.displayName, isNull);
    expect(me.email, isNull);
    expect(me.avatarUrl, isNull);
    expect(me.language, Language.es);
    expect(me.currency, Currency.GBP);
    expect(me.notificationsEnabled, isFalse);
    expect(roundTrip(me), json);
  });

  test('AC-1 MePatch round-trips with only the given field', () {
    final json = <String, dynamic>{'currency': 'USD'};
    final patch = decode<MePatch>(json);
    expect(patch.currency, Currency.USD);
    expect(patch.language, isNull);
    expect(patch.notificationsEnabled, isNull);
    expect(roundTrip(patch), json);
  });

  test('AC-1 DELETE /me exists without a body and auth names are in the client',
      () {
    final source = File('lib/src/api/default_api.dart').readAsStringSync();
    final start = source.indexOf('Future<Response<void>> deleteMe(');
    expect(start, isNonNegative);
    final end = source.indexOf('Future<', start + 1);
    final deleteMe = source.substring(start, end < 0 ? source.length : end);
    expect(deleteMe, contains("method: r'DELETE'"));
    expect(deleteMe, isNot(contains('_bodyData')),
        reason: 'DELETE /me takes no body');
    expect(source, contains("'name': 'bearerAuth'"));
    expect(source, contains("'name': 'appCheck'"));
    expect(source, contains('X-Firebase-AppCheck'));
  });

  test('AC-2 problem codes for both auth failures decode', () {
    for (final code in ['unauthenticated', 'integrity_required']) {
      final p = decode<Problem>(
          {'type': 'about:blank', 'title': 't', 'status': 401, 'code': code});
      expect(p.code.name,
          code == 'unauthenticated' ? 'unauthenticated' : 'integrityRequired');
      expect(p.code, isNot(ProblemCode.unknownDefaultOpenApi));
    }
  });

  test('AC-1 getMe is GET and updateMe is PATCH with a MePatch body', () {
    final source = File('lib/src/api/default_api.dart').readAsStringSync();
    String op(String name) {
      final start = source.indexOf('> $name(');
      expect(start, isNonNegative, reason: '$name missing');
      final end = source.indexOf('Future<', start + 1);
      return source.substring(start, end < 0 ? source.length : end);
    }

    expect(op('getMe'), contains("method: r'GET'"));
    expect(op('getMe'), contains("r'/me'"));
    final update = op('updateMe');
    expect(update, contains("method: r'PATCH'"));
    expect(update, contains('MePatch'));
    for (final name in ['getMe', 'updateMe', 'deleteMe']) {
      expect(op(name), contains("'name': 'bearerAuth'"), reason: name);
      expect(op(name), contains("'name': 'appCheck'"), reason: name);
    }
  });

  test('AC-1 MePatch carries language, currency and notifications together',
      () {
    final json = <String, dynamic>{
      'language': 'en',
      'currency': 'EUR',
      'notifications_enabled': true,
    };
    final patch = decode<MePatch>(json);
    expect(patch.language, Language.en);
    expect(patch.currency, Currency.EUR);
    expect(patch.notificationsEnabled, isTrue);
    expect(roundTrip(patch), json);
  });

  test('AC-1 the generated client has no Apple endpoint or model (AD-20)', () {
    final files = Directory('lib')
        .listSync(recursive: true)
        .whereType<File>()
        .where((f) => f.path.endsWith('.dart'));
    for (final f in files) {
      expect(f.path.toLowerCase(), isNot(contains('apple')));
    }
    // The `auth.providers.apple` kill switch of GET /config (story 2-1) is a
    // client flag, not an identity surface, so only the endpoints and the /me
    // models are checked for Apple text.
    for (final path in [
      'lib/src/api/default_api.dart',
      'lib/src/model/me.dart',
      'lib/src/model/me_patch.dart',
    ]) {
      expect(
          File(path).readAsStringSync().toLowerCase(), isNot(contains('apple')),
          reason: path);
    }
  });

  test('AC-2 rate_limited problem code decodes for 429', () {
    final p = decode<Problem>({
      'type': 'about:blank',
      'title': 't',
      'status': 429,
      'code': 'rate_limited'
    });
    expect(p.code, ProblemCode.rateLimited);
  });
}
