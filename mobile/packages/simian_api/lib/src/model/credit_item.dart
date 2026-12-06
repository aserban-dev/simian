//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'credit_item.g.dart';

/// CreditItem
///
/// Properties:
/// * [source_] 
/// * [license] 
/// * [creatorName] - Creator of the image; null when unknown, never an empty string.
/// * [sourceUrl] - Link to the image's page at the source.
@BuiltValue()
abstract class CreditItem implements Built<CreditItem, CreditItemBuilder> {
  @BuiltValueField(wireName: r'source')
  String get source_;

  @BuiltValueField(wireName: r'license')
  String get license;

  /// Creator of the image; null when unknown, never an empty string.
  @BuiltValueField(wireName: r'creator_name')
  String? get creatorName;

  /// Link to the image's page at the source.
  @BuiltValueField(wireName: r'source_url')
  String get sourceUrl;

  CreditItem._();

  factory CreditItem([void updates(CreditItemBuilder b)]) = _$CreditItem;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(CreditItemBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<CreditItem> get serializer => _$CreditItemSerializer();
}

class _$CreditItemSerializer implements PrimitiveSerializer<CreditItem> {
  @override
  final Iterable<Type> types = const [CreditItem, _$CreditItem];

  @override
  final String wireName = r'CreditItem';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    CreditItem object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'source';
    yield serializers.serialize(
      object.source_,
      specifiedType: const FullType(String),
    );
    yield r'license';
    yield serializers.serialize(
      object.license,
      specifiedType: const FullType(String),
    );
    yield r'creator_name';
    yield object.creatorName == null ? null : serializers.serialize(
      object.creatorName,
      specifiedType: const FullType.nullable(String),
    );
    yield r'source_url';
    yield serializers.serialize(
      object.sourceUrl,
      specifiedType: const FullType(String),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    CreditItem object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required CreditItemBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'source':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.source_ = valueDes;
          break;
        case r'license':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.license = valueDes;
          break;
        case r'creator_name':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType.nullable(String),
          ) as String?;
          if (valueDes == null) continue;
          result.creatorName = valueDes;
          break;
        case r'source_url':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.sourceUrl = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  CreditItem deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = CreditItemBuilder();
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

