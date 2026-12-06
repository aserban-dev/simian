//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:simian_api/src/model/cdn_image.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'product_detail.g.dart';

/// ProductDetail
///
/// Properties:
/// * [id] 
/// * [name] 
/// * [description] 
/// * [priceEurMinor] 
/// * [originalPriceEurMinor] 
/// * [discountPercentage] 
/// * [ratingAverage] 
/// * [ratingCount] 
/// * [images] 
@BuiltValue()
abstract class ProductDetail implements Built<ProductDetail, ProductDetailBuilder> {
  @BuiltValueField(wireName: r'id')
  String get id;

  @BuiltValueField(wireName: r'name')
  String get name;

  @BuiltValueField(wireName: r'description')
  String get description;

  @BuiltValueField(wireName: r'price_eur_minor')
  int get priceEurMinor;

  @BuiltValueField(wireName: r'original_price_eur_minor')
  int? get originalPriceEurMinor;

  @BuiltValueField(wireName: r'discount_percentage')
  int? get discountPercentage;

  @BuiltValueField(wireName: r'rating_average')
  double? get ratingAverage;

  @BuiltValueField(wireName: r'rating_count')
  int get ratingCount;

  @BuiltValueField(wireName: r'images')
  BuiltList<CdnImage> get images;

  ProductDetail._();

  factory ProductDetail([void updates(ProductDetailBuilder b)]) = _$ProductDetail;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(ProductDetailBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<ProductDetail> get serializer => _$ProductDetailSerializer();
}

class _$ProductDetailSerializer implements PrimitiveSerializer<ProductDetail> {
  @override
  final Iterable<Type> types = const [ProductDetail, _$ProductDetail];

  @override
  final String wireName = r'ProductDetail';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    ProductDetail object, {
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
    yield r'description';
    yield serializers.serialize(
      object.description,
      specifiedType: const FullType(String),
    );
    yield r'price_eur_minor';
    yield serializers.serialize(
      object.priceEurMinor,
      specifiedType: const FullType(int),
    );
    yield r'original_price_eur_minor';
    yield object.originalPriceEurMinor == null ? null : serializers.serialize(
      object.originalPriceEurMinor,
      specifiedType: const FullType.nullable(int),
    );
    yield r'discount_percentage';
    yield object.discountPercentage == null ? null : serializers.serialize(
      object.discountPercentage,
      specifiedType: const FullType.nullable(int),
    );
    yield r'rating_average';
    yield object.ratingAverage == null ? null : serializers.serialize(
      object.ratingAverage,
      specifiedType: const FullType.nullable(double),
    );
    yield r'rating_count';
    yield serializers.serialize(
      object.ratingCount,
      specifiedType: const FullType(int),
    );
    yield r'images';
    yield serializers.serialize(
      object.images,
      specifiedType: const FullType(BuiltList, [FullType(CdnImage)]),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    ProductDetail object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required ProductDetailBuilder result,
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
        case r'description':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.description = valueDes;
          break;
        case r'price_eur_minor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.priceEurMinor = valueDes;
          break;
        case r'original_price_eur_minor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType.nullable(int),
          ) as int?;
          if (valueDes == null) continue;
          result.originalPriceEurMinor = valueDes;
          break;
        case r'discount_percentage':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType.nullable(int),
          ) as int?;
          if (valueDes == null) continue;
          result.discountPercentage = valueDes;
          break;
        case r'rating_average':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType.nullable(double),
          ) as double?;
          if (valueDes == null) continue;
          result.ratingAverage = valueDes;
          break;
        case r'rating_count':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.ratingCount = valueDes;
          break;
        case r'images':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(CdnImage)]),
          ) as BuiltList<CdnImage>;
          result.images.replace(valueDes);
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  ProductDetail deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = ProductDetailBuilder();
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

