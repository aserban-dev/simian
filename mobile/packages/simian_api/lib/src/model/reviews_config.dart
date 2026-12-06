//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'reviews_config.g.dart';

/// ReviewsConfig
///
/// Properties:
/// * [writeEnabled] 
@BuiltValue()
abstract class ReviewsConfig implements Built<ReviewsConfig, ReviewsConfigBuilder> {
  @BuiltValueField(wireName: r'write_enabled')
  bool get writeEnabled;

  ReviewsConfig._();

  factory ReviewsConfig([void updates(ReviewsConfigBuilder b)]) = _$ReviewsConfig;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(ReviewsConfigBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<ReviewsConfig> get serializer => _$ReviewsConfigSerializer();
}

class _$ReviewsConfigSerializer implements PrimitiveSerializer<ReviewsConfig> {
  @override
  final Iterable<Type> types = const [ReviewsConfig, _$ReviewsConfig];

  @override
  final String wireName = r'ReviewsConfig';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    ReviewsConfig object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'write_enabled';
    yield serializers.serialize(
      object.writeEnabled,
      specifiedType: const FullType(bool),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    ReviewsConfig object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required ReviewsConfigBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'write_enabled':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(bool),
          ) as bool;
          result.writeEnabled = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  ReviewsConfig deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = ReviewsConfigBuilder();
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

