// Hand-written; kept by .openapi-generator-ignore. Covers story 7-1 AC-1..AC-3 (AC-4 is this suite passing).
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:built_value/serializer.dart';
import 'package:dio/dio.dart';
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

  // Behavioural: the generated calls on the wire, through a stub adapter.
  // A token with URL-significant characters must stay out of the URI and the
  // headers and arrive only as the JSON body {"token": ...}.
  const trickyToken = 'fcm:AbC/def?x=1&y=2#frag%20';

  Future<_Sent> send(
      Future<Response<void>> Function(DefaultApi api, DeviceToken t)
          call) async {
    final adapter = _RecordingAdapter();
    final dio = Dio(BaseOptions(baseUrl: 'http://stub.invalid'))
      ..httpClientAdapter = adapter;
    final api = SimianApi(dio: dio).getDefaultApi();
    final response =
        await call(api, DeviceToken((b) => b..token = trickyToken));
    expect(response.statusCode, 204);
    expect(adapter.requests, hasLength(1));
    return _Sent(adapter.requests.single, jsonDecode(adapter.bodies.single));
  }

  final paths = {
    'registerDevice': '/me/devices',
    'unregisterDevice': '/me/devices/unregister',
  };
  final calls =
      <String, Future<Response<void>> Function(DefaultApi, DeviceToken)>{
    'registerDevice': (api, t) => api.registerDevice(deviceToken: t),
    'unregisterDevice': (api, t) => api.unregisterDevice(deviceToken: t),
  };

  for (final name in calls.keys) {
    final path = paths[name]!;
    final call = calls[name]!;

    test('AC-1 $name POSTs the token only in the JSON body', () async {
      final sent = await send(call);
      final request = sent.request;
      expect(request.method, 'POST');
      expect(request.uri.path, path);
      expect(request.uri.query, isEmpty);
      expect(request.uri.fragment, isEmpty);
      expect(request.uri.toString(), isNot(contains('fcm')));
      expect(request.contentType, startsWith('application/json'));
      expect(sent.body, {'token': trickyToken});
    });

    test('AC-1 $name never puts the token in a header', () async {
      final sent = await send(call);
      for (final value in sent.request.headers.values) {
        expect('$value', isNot(contains('fcm')), reason: name);
      }
    });
  }
}

class _Sent {
  _Sent(this.request, this.body);

  final RequestOptions request;
  final Object? body;
}

/// Answers every request with 204 and records it and its body; no network
/// (T-3).
class _RecordingAdapter implements HttpClientAdapter {
  final requests = <RequestOptions>[];
  final bodies = <String>[];

  @override
  Future<ResponseBody> fetch(RequestOptions options,
      Stream<Uint8List>? requestStream, Future<void>? cancelFuture) async {
    requests.add(options);
    final bytes = <int>[];
    if (requestStream != null) {
      await for (final chunk in requestStream) {
        bytes.addAll(chunk);
      }
    }
    bodies.add(utf8.decode(bytes));
    return ResponseBody.fromString('', 204);
  }

  @override
  void close({bool force = false}) {}
}
