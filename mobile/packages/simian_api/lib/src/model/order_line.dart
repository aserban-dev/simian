//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/cdn_image.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'order_line.g.dart';

/// Snapshot of one ordered product at the price paid.
///
/// Properties:
/// * [productId] 
/// * [title] 
/// * [image] - Null when the product had no image.
/// * [quantity] 
/// * [unitPriceEurMinor] 
/// * [unitPriceDisplayMinor] - Unit price in minor units of the order's currency.
@BuiltValue()
abstract class OrderLine implements Built<OrderLine, OrderLineBuilder> {
  @BuiltValueField(wireName: r'product_id')
  String get productId;

  @BuiltValueField(wireName: r'title')
  String get title;

  /// Null when the product had no image.
  @BuiltValueField(wireName: r'image')
  CdnImage? get image;

  @BuiltValueField(wireName: r'quantity')
  int get quantity;

  @BuiltValueField(wireName: r'unit_price_eur_minor')
  int get unitPriceEurMinor;

  /// Unit price in minor units of the order's currency.
  @BuiltValueField(wireName: r'unit_price_display_minor')
  int get unitPriceDisplayMinor;

  OrderLine._();

  factory OrderLine([void updates(OrderLineBuilder b)]) = _$OrderLine;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(OrderLineBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<OrderLine> get serializer => _$OrderLineSerializer();
}

class _$OrderLineSerializer implements PrimitiveSerializer<OrderLine> {
  @override
  final Iterable<Type> types = const [OrderLine, _$OrderLine];

  @override
  final String wireName = r'OrderLine';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    OrderLine object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'product_id';
    yield serializers.serialize(
      object.productId,
      specifiedType: const FullType(String),
    );
    yield r'title';
    yield serializers.serialize(
      object.title,
      specifiedType: const FullType(String),
    );
    yield r'image';
    yield object.image == null ? null : serializers.serialize(
      object.image,
      specifiedType: const FullType.nullable(CdnImage),
    );
    yield r'quantity';
    yield serializers.serialize(
      object.quantity,
      specifiedType: const FullType(int),
    );
    yield r'unit_price_eur_minor';
    yield serializers.serialize(
      object.unitPriceEurMinor,
      specifiedType: const FullType(int),
    );
    yield r'unit_price_display_minor';
    yield serializers.serialize(
      object.unitPriceDisplayMinor,
      specifiedType: const FullType(int),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    OrderLine object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required OrderLineBuilder result,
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
        case r'title':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.title = valueDes;
          break;
        case r'image':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType.nullable(CdnImage),
          ) as CdnImage?;
          if (valueDes == null) continue;
          result.image.replace(valueDes);
          break;
        case r'quantity':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.quantity = valueDes;
          break;
        case r'unit_price_eur_minor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.unitPriceEurMinor = valueDes;
          break;
        case r'unit_price_display_minor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.unitPriceDisplayMinor = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  OrderLine deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = OrderLineBuilder();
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

