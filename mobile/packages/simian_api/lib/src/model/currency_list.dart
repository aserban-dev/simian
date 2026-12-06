//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/currency_rate.dart';
import 'package:built_collection/built_collection.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'currency_list.g.dart';

/// CurrencyList
///
/// Properties:
/// * [items] 
@BuiltValue()
abstract class CurrencyList implements Built<CurrencyList, CurrencyListBuilder> {
  @BuiltValueField(wireName: r'items')
  BuiltList<CurrencyRate> get items;

  CurrencyList._();

  factory CurrencyList([void updates(CurrencyListBuilder b)]) = _$CurrencyList;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(CurrencyListBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<CurrencyList> get serializer => _$CurrencyListSerializer();
}

class _$CurrencyListSerializer implements PrimitiveSerializer<CurrencyList> {
  @override
  final Iterable<Type> types = const [CurrencyList, _$CurrencyList];

  @override
  final String wireName = r'CurrencyList';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    CurrencyList object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'items';
    yield serializers.serialize(
      object.items,
      specifiedType: const FullType(BuiltList, [FullType(CurrencyRate)]),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    CurrencyList object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required CurrencyListBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'items':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(CurrencyRate)]),
          ) as BuiltList<CurrencyRate>;
          result.items.replace(valueDes);
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  CurrencyList deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = CurrencyListBuilder();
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

