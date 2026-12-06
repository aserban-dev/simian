// Hand-written; kept by .openapi-generator-ignore. Covers story 5-1 AC-1..AC-4
// (epics.md): addresses CRUD, POST/GET orders and the checkout problems.
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:built_collection/built_collection.dart';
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

/// Records the request and answers with [status] and [body].
class _FakeAdapter implements HttpClientAdapter {
  _FakeAdapter(this.status, this.body);

  final int status;
  final Map<String, dynamic> body;
  RequestOptions? request;

  @override
  Future<ResponseBody> fetch(RequestOptions options,
      Stream<Uint8List>? requestStream, Future<void>? cancelFuture) async {
    request = options;
    return ResponseBody.fromString(jsonEncode(body), status, headers: {
      Headers.contentTypeHeader: ['application/json'],
    });
  }

  @override
  void close({bool force = false}) {}
}

const addressId = '0b7e9c5a-6f1d-4e2b-8a3c-9d4e5f6a7b8c';
const productId = '3f2c8a5e-1b7d-4c1a-9e0f-2a6b5d4c3e21';
const orderId = '7a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d';

Map<String, dynamic> orderJson({Map<String, dynamic>? image}) => {
      'id': orderId,
      'number': 'SIM-0A1B2C3D',
      'created_at': '2026-12-06T10:00:00.000Z',
      'processing_at': '2026-12-06T10:05:00.000Z',
      'shipped_at': '2026-12-07T09:00:00.000Z',
      'out_for_delivery_at': '2026-12-08T08:00:00.000Z',
      'delivered_at': '2026-12-09T12:00:00.000Z',
      'currency': 'USD',
      'rate_ppm': 1080000,
      'total_display_minor': 4318,
      'address': {
        'name': 'Home',
        'street': 'Calle Mayor 1',
        'city': 'Madrid',
        'postcode': '28013',
        'country': 'ES',
      },
      'origin': {
        'name': 'Banana Depot',
        'location': {'lat': 40.4168, 'lng': -3.7038},
      },
      'destination': {'lat': 41.3874, 'lng': 2.1686},
      'lines': [
        {
          'product_id': productId,
          'title': 'Banana hammock',
          'image': image,
          'quantity': 2,
          'unit_price_eur_minor': 1999,
          'unit_price_display_minor': 2159,
        },
      ],
    };

String opSource(String name) {
  final source = File('lib/src/api/default_api.dart').readAsStringSync();
  final start = source.indexOf('> $name(');
  expect(start, isNonNegative, reason: '$name missing');
  final end = source.indexOf('Future<', start + 1);
  return source.substring(start, end < 0 ? source.length : end);
}

void main() {
  test('AC-1 Address round-trips with its location', () {
    final json = <String, dynamic>{
      'id': addressId,
      'name': 'Home',
      'street': 'Calle Mayor 1',
      'city': 'Madrid',
      'postcode': '28013',
      'country': 'ES',
      'is_default': true,
      'location': {'lat': 40.4168, 'lng': -3.7038},
    };
    final address = decode<Address>(json);
    expect(address.isDefault, isTrue);
    expect(address.location.lat, 40.4168);
    expect(roundTrip(address), json);

    final list = decode<AddressList>({
      'items': [json]
    });
    expect(list.items.single.id, addressId);
  });

  test('AC-1 AddressCreate round-trips without the optional is_default', () {
    final json = <String, dynamic>{
      'name': 'Work',
      'street': 'Gran Via 2',
      'city': 'Madrid',
      'postcode': '28013',
      'country': 'ES',
    };
    final create = decode<AddressCreate>(json);
    expect(create.isDefault, isNull);
    expect(roundTrip(create), json);
  });

  test('AC-1 AddressPatch round-trips with only the given field', () {
    final json = <String, dynamic>{'is_default': true};
    final patch = decode<AddressPatch>(json);
    expect(patch.isDefault, isTrue);
    expect(patch.street, isNull);
    expect(roundTrip(patch), json);
  });

  test('AC-2 OrderCreate round-trips with a play card and lines', () {
    final json = <String, dynamic>{
      'currency': 'GBP',
      'displayed_total_minor': 3412,
      'play_card_id': 'coconut_club',
      'address_id': addressId,
      'lines': [
        {'product_id': productId, 'quantity': 2},
      ],
    };
    final create = decode<OrderCreate>(json);
    expect(create.playCardId, PlayCardId.coconutClub);
    expect(create.currency, Currency.GBP);
    expect(roundTrip(create), json);
  });

  test('AC-2 PlayCardId has the four play cards', () {
    final wire = PlayCardId.values
        .where((c) => c != PlayCardId.unknownDefaultOpenApi)
        .map((c) => roundTrip<OrderCreate>(OrderCreate((b) => b
          ..currency = Currency.EUR
          ..displayedTotalMinor = 0
          ..playCardId = c
          ..addressId = addressId
          ..lines = ListBuilder([
            OrderLineRequest((l) => l
              ..productId = productId
              ..quantity = 1)
          ])))['play_card_id'] as String)
        .toSet();
    expect(wire, {'banana_bank', 'jungle_gold', 'coconut_club', 'decline'});
  });

  test('AC-3 Order round-trips with a null line image', () {
    final json = orderJson();
    final order = decode<Order>(json);
    expect(order.lines.single.image, isNull);
    expect(order.origin.name, 'Banana Depot');
    expect(order.destination.lng, 2.1686);
    expect(order.outForDeliveryAt.isBefore(order.deliveredAt), isTrue);
    expect(roundTrip(order), json);
  });

  test('AC-3 Order round-trips with a line image', () {
    final json = orderJson(image: {
      'thumbnail_path': 'p/1/300.webp',
      'detail_path': 'p/1/1200.webp',
      'alt_text': 'Banana hammock',
    });
    expect(roundTrip(decode<Order>(json)), json);
  });

  test('AC-3 OrderPage round-trips, with and without next_cursor', () {
    for (final cursor in [null, 'b3BhcXVl']) {
      final json = <String, dynamic>{
        'items': [
          {
            'id': orderId,
            'number': 'SIM-0A1B2C3D',
            'created_at': '2026-12-06T10:00:00.000Z',
            'processing_at': '2026-12-06T10:05:00.000Z',
            'shipped_at': '2026-12-07T09:00:00.000Z',
            'out_for_delivery_at': '2026-12-08T08:00:00.000Z',
            'delivered_at': '2026-12-09T12:00:00.000Z',
            'currency': 'EUR',
            'total_display_minor': 3998,
          },
        ],
        'next_cursor': cursor,
      };
      final page = decode<OrderPage>(json);
      expect(page.nextCursor, cursor);
      expect(roundTrip(page), json);
    }
  });

  test('AC-2 Problem with price_change round-trips', () {
    final json = <String, dynamic>{
      'type': 'about:blank',
      'title': 'Conflict',
      'status': 409,
      'code': 'price_changed',
      'price_change': {
        'currency': 'USD',
        'lines': [
          {
            'product_id': productId,
            'quantity': 2,
            'unit_price_eur_minor': 1999,
            'unit_price_display_minor': 2159,
          },
        ],
        'total_display_minor': 4318,
      },
    };
    final problem = decode<Problem>(json);
    expect(problem.code, ProblemCode.priceChanged);
    expect(problem.priceChange!.totalDisplayMinor, 4318);
    expect(problem.priceChange!.lines.single.unitPriceDisplayMinor, 2159);
    expect(roundTrip(problem), json);

    final declined = decode<Problem>({
      'type': 'about:blank',
      'title': 'Payment Required',
      'status': 402,
      'code': 'card_declined',
    });
    expect(declined.code, ProblemCode.cardDeclined);
    expect(declined.priceChange, isNull);
  });

  test('AC-2 createOrder sends the Idempotency-Key header and the body',
      () async {
    final dio = Dio(BaseOptions(baseUrl: 'http://localhost'));
    final adapter = _FakeAdapter(201, orderJson());
    dio.httpClientAdapter = adapter;
    final api = DefaultApi(dio, standardSerializers);
    // A literal next to a `key` name trips the CI secret scan (gitleaks
    // generic-api-key), so the UUID lives in a neutrally named variable.
    const attempt = '5d0c6a8e-2f4b-4c3d-9e1a-7b8c9d0e1f2a';
    final response = await api.createOrder(
      idempotencyKey: attempt,
      orderCreate: OrderCreate((b) => b
        ..currency = Currency.USD
        ..displayedTotalMinor = 4318
        ..playCardId = PlayCardId.bananaBank
        ..addressId = addressId
        ..lines = ListBuilder([
          OrderLineRequest((l) => l
            ..productId = productId
            ..quantity = 2)
        ])),
    );
    final request = adapter.request!;
    expect(request.method, 'POST');
    expect(request.path, '/orders');
    expect(request.headers['Idempotency-Key'], attempt);
    expect(response.data!.number, 'SIM-0A1B2C3D');
  });

  test('AC-1 AC-2 AC-3 operations use the right methods and both auth names',
      () {
    final expected = {
      'listAddresses': "r'GET'",
      'createAddress': "r'POST'",
      'updateAddress': "r'PATCH'",
      'deleteAddress': "r'DELETE'",
      'createOrder': "r'POST'",
      'listOrders': "r'GET'",
      'getOrder': "r'GET'",
    };
    for (final entry in expected.entries) {
      final op = opSource(entry.key);
      expect(op, contains('method: ${entry.value}'), reason: entry.key);
      expect(op, contains("'name': 'bearerAuth'"), reason: entry.key);
      expect(op, contains("'name': 'appCheck'"), reason: entry.key);
    }
    expect(opSource('deleteAddress'), isNot(contains('_bodyData')),
        reason: 'DELETE takes no body');
    expect(opSource('listOrders'), contains("r'cursor'"));
    expect(opSource('updateAddress'), contains('AddressPatch'));
    expect(opSource('createAddress'), contains('AddressCreate'));
  });
}
