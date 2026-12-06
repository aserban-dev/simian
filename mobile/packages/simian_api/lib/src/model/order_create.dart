//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:simian_api/src/model/order_line_request.dart';
import 'package:simian_api/src/model/currency.dart';
import 'package:simian_api/src/model/play_card_id.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'order_create.g.dart';

/// A checkout request. The server prices the lines itself and compares its total in currency with displayed_total_minor (ADR 0034). 
///
/// Properties:
/// * [currency] 
/// * [displayedTotalMinor] - The total the client showed, in minor units of currency.
/// * [playCardId] 
/// * [addressId] 
/// * [lines] 
@BuiltValue()
abstract class OrderCreate implements Built<OrderCreate, OrderCreateBuilder> {
  @BuiltValueField(wireName: r'currency')
  Currency get currency;
  // enum currencyEnum {  EUR,  USD,  GBP,  };

  /// The total the client showed, in minor units of currency.
  @BuiltValueField(wireName: r'displayed_total_minor')
  int get displayedTotalMinor;

  @BuiltValueField(wireName: r'play_card_id')
  PlayCardId get playCardId;
  // enum playCardIdEnum {  banana_bank,  jungle_gold,  coconut_club,  decline,  };

  @BuiltValueField(wireName: r'address_id')
  String get addressId;

  @BuiltValueField(wireName: r'lines')
  BuiltList<OrderLineRequest> get lines;

  OrderCreate._();

  factory OrderCreate([void updates(OrderCreateBuilder b)]) = _$OrderCreate;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(OrderCreateBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<OrderCreate> get serializer => _$OrderCreateSerializer();
}

class _$OrderCreateSerializer implements PrimitiveSerializer<OrderCreate> {
  @override
  final Iterable<Type> types = const [OrderCreate, _$OrderCreate];

  @override
  final String wireName = r'OrderCreate';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    OrderCreate object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'currency';
    yield serializers.serialize(
      object.currency,
      specifiedType: const FullType(Currency),
    );
    yield r'displayed_total_minor';
    yield serializers.serialize(
      object.displayedTotalMinor,
      specifiedType: const FullType(int),
    );
    yield r'play_card_id';
    yield serializers.serialize(
      object.playCardId,
      specifiedType: const FullType(PlayCardId),
    );
    yield r'address_id';
    yield serializers.serialize(
      object.addressId,
      specifiedType: const FullType(String),
    );
    yield r'lines';
    yield serializers.serialize(
      object.lines,
      specifiedType: const FullType(BuiltList, [FullType(OrderLineRequest)]),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    OrderCreate object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required OrderCreateBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'currency':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(Currency),
          ) as Currency;
          result.currency = valueDes;
          break;
        case r'displayed_total_minor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.displayedTotalMinor = valueDes;
          break;
        case r'play_card_id':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(PlayCardId),
          ) as PlayCardId;
          result.playCardId = valueDes;
          break;
        case r'address_id':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.addressId = valueDes;
          break;
        case r'lines':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(OrderLineRequest)]),
          ) as BuiltList<OrderLineRequest>;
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
  OrderCreate deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = OrderCreateBuilder();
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

