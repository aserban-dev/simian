//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'order_line_request.g.dart';

/// OrderLineRequest
///
/// Properties:
/// * [productId] 
/// * [quantity] 
@BuiltValue()
abstract class OrderLineRequest implements Built<OrderLineRequest, OrderLineRequestBuilder> {
  @BuiltValueField(wireName: r'product_id')
  String get productId;

  @BuiltValueField(wireName: r'quantity')
  int get quantity;

  OrderLineRequest._();

  factory OrderLineRequest([void updates(OrderLineRequestBuilder b)]) = _$OrderLineRequest;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(OrderLineRequestBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<OrderLineRequest> get serializer => _$OrderLineRequestSerializer();
}

class _$OrderLineRequestSerializer implements PrimitiveSerializer<OrderLineRequest> {
  @override
  final Iterable<Type> types = const [OrderLineRequest, _$OrderLineRequest];

  @override
  final String wireName = r'OrderLineRequest';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    OrderLineRequest object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'product_id';
    yield serializers.serialize(
      object.productId,
      specifiedType: const FullType(String),
    );
    yield r'quantity';
    yield serializers.serialize(
      object.quantity,
      specifiedType: const FullType(int),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    OrderLineRequest object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required OrderLineRequestBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'product_id':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.productId = valueDes;
          break;
        case r'quantity':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.quantity = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  OrderLineRequest deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = OrderLineRequestBuilder();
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

