//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'cdn_image.g.dart';

/// CDN paths of one image's 300 px and 1200 px WebP variants, never absolute URLs.
///
/// Properties:
/// * [thumbnailPath] 
/// * [detailPath] 
/// * [altText] 
@BuiltValue()
abstract class CdnImage implements Built<CdnImage, CdnImageBuilder> {
  @BuiltValueField(wireName: r'thumbnail_path')
  String get thumbnailPath;

  @BuiltValueField(wireName: r'detail_path')
  String get detailPath;

  @BuiltValueField(wireName: r'alt_text')
  String get altText;

  CdnImage._();

  factory CdnImage([void updates(CdnImageBuilder b)]) = _$CdnImage;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(CdnImageBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<CdnImage> get serializer => _$CdnImageSerializer();
}

class _$CdnImageSerializer implements PrimitiveSerializer<CdnImage> {
  @override
  final Iterable<Type> types = const [CdnImage, _$CdnImage];

  @override
  final String wireName = r'CdnImage';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    CdnImage object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'thumbnail_path';
    yield serializers.serialize(
      object.thumbnailPath,
      specifiedType: const FullType(String),
    );
    yield r'detail_path';
    yield serializers.serialize(
      object.detailPath,
      specifiedType: const FullType(String),
    );
    yield r'alt_text';
    yield serializers.serialize(
      object.altText,
      specifiedType: const FullType(String),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    CdnImage object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required CdnImageBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'thumbnail_path':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.thumbnailPath = valueDes;
          break;
        case r'detail_path':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.detailPath = valueDes;
          break;
        case r'alt_text':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.altText = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  CdnImage deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = CdnImageBuilder();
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

