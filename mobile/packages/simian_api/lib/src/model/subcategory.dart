//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/cdn_image.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'subcategory.g.dart';

/// Subcategory
///
/// Properties:
/// * [id] 
/// * [name] 
/// * [image] - Null when the category has no image.
@BuiltValue()
abstract class Subcategory implements Built<Subcategory, SubcategoryBuilder> {
  @BuiltValueField(wireName: r'id')
  String get id;

  @BuiltValueField(wireName: r'name')
  String get name;

  /// Null when the category has no image.
  @BuiltValueField(wireName: r'image')
  CdnImage? get image;

  Subcategory._();

  factory Subcategory([void updates(SubcategoryBuilder b)]) = _$Subcategory;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(SubcategoryBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<Subcategory> get serializer => _$SubcategorySerializer();
}

class _$SubcategorySerializer implements PrimitiveSerializer<Subcategory> {
  @override
  final Iterable<Type> types = const [Subcategory, _$Subcategory];

  @override
  final String wireName = r'Subcategory';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    Subcategory object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'id';
    yield serializers.serialize(
      object.id,
      specifiedType: const FullType(String),
    );
    yield r'name';
    yield serializers.serialize(
      object.name,
      specifiedType: const FullType(String),
    );
    yield r'image';
    yield object.image == null ? null : serializers.serialize(
      object.image,
      specifiedType: const FullType.nullable(CdnImage),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    Subcategory object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required SubcategoryBuilder result,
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
        case r'name':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.name = valueDes;
          break;
        case r'image':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType.nullable(CdnImage),
          ) as CdnImage?;
          if (valueDes == null) continue;
          result.image.replace(valueDes);
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  Subcategory deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = SubcategoryBuilder();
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

