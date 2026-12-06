//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/address.dart';
import 'package:built_collection/built_collection.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'address_list.g.dart';

/// AddressList
///
/// Properties:
/// * [items] 
@BuiltValue()
abstract class AddressList implements Built<AddressList, AddressListBuilder> {
  @BuiltValueField(wireName: r'items')
  BuiltList<Address> get items;

  AddressList._();

  factory AddressList([void updates(AddressListBuilder b)]) = _$AddressList;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(AddressListBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<AddressList> get serializer => _$AddressListSerializer();
}

class _$AddressListSerializer implements PrimitiveSerializer<AddressList> {
  @override
  final Iterable<Type> types = const [AddressList, _$AddressList];

  @override
  final String wireName = r'AddressList';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    AddressList object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'items';
    yield serializers.serialize(
      object.items,
      specifiedType: const FullType(BuiltList, [FullType(Address)]),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    AddressList object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required AddressListBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'items':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(Address)]),
          ) as BuiltList<Address>;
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
  AddressList deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = AddressListBuilder();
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

