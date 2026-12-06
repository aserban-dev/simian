//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/geo_point.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'warehouse.g.dart';

/// The warehouse the parcel leaves from.
///
/// Properties:
/// * [name] 
/// * [location] 
@BuiltValue()
abstract class Warehouse implements Built<Warehouse, WarehouseBuilder> {
  @BuiltValueField(wireName: r'name')
  String get name;

  @BuiltValueField(wireName: r'location')
  GeoPoint get location;

  Warehouse._();

  factory Warehouse([void updates(WarehouseBuilder b)]) = _$Warehouse;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(WarehouseBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<Warehouse> get serializer => _$WarehouseSerializer();
}

class _$WarehouseSerializer implements PrimitiveSerializer<Warehouse> {
  @override
  final Iterable<Type> types = const [Warehouse, _$Warehouse];

  @override
  final String wireName = r'Warehouse';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    Warehouse object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'name';
    yield serializers.serialize(
      object.name,
      specifiedType: const FullType(String),
    );
    yield r'location';
    yield serializers.serialize(
      object.location,
      specifiedType: const FullType(GeoPoint),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    Warehouse object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required WarehouseBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'name':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.name = valueDes;
          break;
        case r'location':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(GeoPoint),
          ) as GeoPoint;
          result.location.replace(valueDes);
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  Warehouse deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = WarehouseBuilder();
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

