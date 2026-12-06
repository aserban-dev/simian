//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'address_create.g.dart';

/// A new address; the server geocodes it on this request (FR-33.AC-2).
///
/// Properties:
/// * [name] 
/// * [street] 
/// * [city] 
/// * [postcode] 
/// * [country] - ISO 3166-1 alpha-2 code.
/// * [isDefault] - Make this the default address; defaults to false.
@BuiltValue()
abstract class AddressCreate implements Built<AddressCreate, AddressCreateBuilder> {
  @BuiltValueField(wireName: r'name')
  String get name;

  @BuiltValueField(wireName: r'street')
  String get street;

  @BuiltValueField(wireName: r'city')
  String get city;

  @BuiltValueField(wireName: r'postcode')
  String get postcode;

  /// ISO 3166-1 alpha-2 code.
  @BuiltValueField(wireName: r'country')
  String get country;

  /// Make this the default address; defaults to false.
  @BuiltValueField(wireName: r'is_default')
  bool? get isDefault;

  AddressCreate._();

  factory AddressCreate([void updates(AddressCreateBuilder b)]) = _$AddressCreate;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(AddressCreateBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<AddressCreate> get serializer => _$AddressCreateSerializer();
}

class _$AddressCreateSerializer implements PrimitiveSerializer<AddressCreate> {
  @override
  final Iterable<Type> types = const [AddressCreate, _$AddressCreate];

  @override
  final String wireName = r'AddressCreate';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    AddressCreate object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'name';
    yield serializers.serialize(
      object.name,
      specifiedType: const FullType(String),
    );
    yield r'street';
    yield serializers.serialize(
      object.street,
      specifiedType: const FullType(String),
    );
    yield r'city';
    yield serializers.serialize(
      object.city,
      specifiedType: const FullType(String),
    );
    yield r'postcode';
    yield serializers.serialize(
      object.postcode,
      specifiedType: const FullType(String),
    );
    yield r'country';
    yield serializers.serialize(
      object.country,
      specifiedType: const FullType(String),
    );
    if (object.isDefault != null) {
      yield r'is_default';
      yield serializers.serialize(
        object.isDefault,
        specifiedType: const FullType(bool),
      );
    }
  }

  @override
  Object serialize(
    Serializers serializers,
    AddressCreate object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required AddressCreateBuilder result,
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
        case r'street':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.street = valueDes;
          break;
        case r'city':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.city = valueDes;
          break;
        case r'postcode':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.postcode = valueDes;
          break;
        case r'country':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.country = valueDes;
          break;
        case r'is_default':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(bool),
          ) as bool;
          result.isDefault = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  AddressCreate deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = AddressCreateBuilder();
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

