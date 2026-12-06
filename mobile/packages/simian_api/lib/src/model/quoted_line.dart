//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'quoted_line.g.dart';

/// One basket line at the server's current price.
///
/// Properties:
/// * [productId] 
/// * [quantity] 
/// * [unitPriceEurMinor] 
/// * [unitPriceDisplayMinor] - Unit price in minor units of the order's currency.
@BuiltValue()
abstract class QuotedLine implements Built<QuotedLine, QuotedLineBuilder> {
  @BuiltValueField(wireName: r'product_id')
  String get productId;

  @BuiltValueField(wireName: r'quantity')
  int get quantity;

  @BuiltValueField(wireName: r'unit_price_eur_minor')
  int get unitPriceEurMinor;

  /// Unit price in minor units of the order's currency.
  @BuiltValueField(wireName: r'unit_price_display_minor')
  int get unitPriceDisplayMinor;

  QuotedLine._();

  factory QuotedLine([void updates(QuotedLineBuilder b)]) = _$QuotedLine;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(QuotedLineBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<QuotedLine> get serializer => _$QuotedLineSerializer();
}

class _$QuotedLineSerializer implements PrimitiveSerializer<QuotedLine> {
  @override
  final Iterable<Type> types = const [QuotedLine, _$QuotedLine];

  @override
  final String wireName = r'QuotedLine';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    QuotedLine object, {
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
    QuotedLine object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required QuotedLineBuilder result,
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
  QuotedLine deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = QuotedLineBuilder();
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

