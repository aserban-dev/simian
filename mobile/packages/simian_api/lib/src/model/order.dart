//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:simian_api/src/model/geo_point.dart';
import 'package:simian_api/src/model/currency.dart';
import 'package:simian_api/src/model/order_line.dart';
import 'package:simian_api/src/model/order_address.dart';
import 'package:simian_api/src/model/warehouse.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'order.g.dart';

/// A placed order with the amounts stored at checkout (ADR 0034). The stage and the parcel position are derived on the device from the four timestamps, origin and destination (AD-8); the delivery window is out_for_delivery_at..delivered_at (FR-26.AC-4, FR-27.AC-1). The play card is stored but never returned. 
///
/// Properties:
/// * [id] 
/// * [number] - Human-readable order number.
/// * [createdAt] 
/// * [processingAt] 
/// * [shippedAt] 
/// * [outForDeliveryAt] 
/// * [deliveredAt] 
/// * [currency] 
/// * [ratePpm] - EUR to currency rate in parts per million used at checkout (ADR 0030).
/// * [totalDisplayMinor] - Total paid, in minor units of currency.
/// * [address] 
/// * [origin] 
/// * [destination] 
/// * [lines] 
@BuiltValue()
abstract class Order implements Built<Order, OrderBuilder> {
  @BuiltValueField(wireName: r'id')
  String get id;

  /// Human-readable order number.
  @BuiltValueField(wireName: r'number')
  String get number;

  @BuiltValueField(wireName: r'created_at')
  DateTime get createdAt;

  @BuiltValueField(wireName: r'processing_at')
  DateTime get processingAt;

  @BuiltValueField(wireName: r'shipped_at')
  DateTime get shippedAt;

  @BuiltValueField(wireName: r'out_for_delivery_at')
  DateTime get outForDeliveryAt;

  @BuiltValueField(wireName: r'delivered_at')
  DateTime get deliveredAt;

  @BuiltValueField(wireName: r'currency')
  Currency get currency;
  // enum currencyEnum {  EUR,  USD,  GBP,  };

  /// EUR to currency rate in parts per million used at checkout (ADR 0030).
  @BuiltValueField(wireName: r'rate_ppm')
  int get ratePpm;

  /// Total paid, in minor units of currency.
  @BuiltValueField(wireName: r'total_display_minor')
  int get totalDisplayMinor;

  @BuiltValueField(wireName: r'address')
  OrderAddress get address;

  @BuiltValueField(wireName: r'origin')
  Warehouse get origin;

  @BuiltValueField(wireName: r'destination')
  GeoPoint get destination;

  @BuiltValueField(wireName: r'lines')
  BuiltList<OrderLine> get lines;

  Order._();

  factory Order([void updates(OrderBuilder b)]) = _$Order;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(OrderBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<Order> get serializer => _$OrderSerializer();
}

class _$OrderSerializer implements PrimitiveSerializer<Order> {
  @override
  final Iterable<Type> types = const [Order, _$Order];

  @override
  final String wireName = r'Order';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    Order object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'id';
    yield serializers.serialize(
      object.id,
      specifiedType: const FullType(String),
    );
    yield r'number';
    yield serializers.serialize(
      object.number,
      specifiedType: const FullType(String),
    );
    yield r'created_at';
    yield serializers.serialize(
      object.createdAt,
      specifiedType: const FullType(DateTime),
    );
    yield r'processing_at';
    yield serializers.serialize(
      object.processingAt,
      specifiedType: const FullType(DateTime),
    );
    yield r'shipped_at';
    yield serializers.serialize(
      object.shippedAt,
      specifiedType: const FullType(DateTime),
    );
    yield r'out_for_delivery_at';
    yield serializers.serialize(
      object.outForDeliveryAt,
      specifiedType: const FullType(DateTime),
    );
    yield r'delivered_at';
    yield serializers.serialize(
      object.deliveredAt,
      specifiedType: const FullType(DateTime),
    );
    yield r'currency';
    yield serializers.serialize(
      object.currency,
      specifiedType: const FullType(Currency),
    );
    yield r'rate_ppm';
    yield serializers.serialize(
      object.ratePpm,
      specifiedType: const FullType(int),
    );
    yield r'total_display_minor';
    yield serializers.serialize(
      object.totalDisplayMinor,
      specifiedType: const FullType(int),
    );
    yield r'address';
    yield serializers.serialize(
      object.address,
      specifiedType: const FullType(OrderAddress),
    );
    yield r'origin';
    yield serializers.serialize(
      object.origin,
      specifiedType: const FullType(Warehouse),
    );
    yield r'destination';
    yield serializers.serialize(
      object.destination,
      specifiedType: const FullType(GeoPoint),
    );
    yield r'lines';
    yield serializers.serialize(
      object.lines,
      specifiedType: const FullType(BuiltList, [FullType(OrderLine)]),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    Order object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required OrderBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'id':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.id = valueDes;
          break;
        case r'number':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.number = valueDes;
          break;
        case r'created_at':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(DateTime),
          ) as DateTime;
          result.createdAt = valueDes;
          break;
        case r'processing_at':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(DateTime),
          ) as DateTime;
          result.processingAt = valueDes;
          break;
        case r'shipped_at':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(DateTime),
          ) as DateTime;
          result.shippedAt = valueDes;
          break;
        case r'out_for_delivery_at':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(DateTime),
          ) as DateTime;
          result.outForDeliveryAt = valueDes;
          break;
        case r'delivered_at':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(DateTime),
          ) as DateTime;
          result.deliveredAt = valueDes;
          break;
        case r'currency':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(Currency),
          ) as Currency;
          result.currency = valueDes;
          break;
        case r'rate_ppm':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.ratePpm = valueDes;
          break;
        case r'total_display_minor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.totalDisplayMinor = valueDes;
          break;
        case r'address':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(OrderAddress),
          ) as OrderAddress;
          result.address.replace(valueDes);
          break;
        case r'origin':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(Warehouse),
          ) as Warehouse;
          result.origin.replace(valueDes);
          break;
        case r'destination':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(GeoPoint),
          ) as GeoPoint;
          result.destination.replace(valueDes);
          break;
        case r'lines':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(OrderLine)]),
          ) as BuiltList<OrderLine>;
          result.lines.replace(valueDes);
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  Order deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = OrderBuilder();
    final serializedList = (serialized as Iterable<Object?>).toList();
    final unhandled = <Object?>[];
    _deserializeProperties(
      serializers,
      serialized,
      specifiedType: specifiedType,
      serializedList: serializedList,
      unhandled: unhandled,
      result: result,
    );
    return result.build();
  }
}

