//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:simian_api/src/model/product_summary.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'product_page.g.dart';

/// ProductPage
///
/// Properties:
/// * [items] 
/// * [nextCursor] - Opaque cursor of the next page; null on the last page.
@BuiltValue()
abstract class ProductPage implements Built<ProductPage, ProductPageBuilder> {
  @BuiltValueField(wireName: r'items')
  BuiltList<ProductSummary> get items;

  /// Opaque cursor of the next page; null on the last page.
  @BuiltValueField(wireName: r'next_cursor')
  String? get nextCursor;

  ProductPage._();

  factory ProductPage([void updates(ProductPageBuilder b)]) = _$ProductPage;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(ProductPageBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<ProductPage> get serializer => _$ProductPageSerializer();
}

class _$ProductPageSerializer implements PrimitiveSerializer<ProductPage> {
  @override
  final Iterable<Type> types = const [ProductPage, _$ProductPage];

  @override
  final String wireName = r'ProductPage';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    ProductPage object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'items';
    yield serializers.serialize(
      object.items,
      specifiedType: const FullType(BuiltList, [FullType(ProductSummary)]),
    );
    yield r'next_cursor';
    yield object.nextCursor == null ? null : serializers.serialize(
      object.nextCursor,
      specifiedType: const FullType.nullable(String),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    ProductPage object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required ProductPageBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'items':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(ProductSummary)]),
          ) as BuiltList<ProductSummary>;
          result.items.replace(valueDes);
          break;
        case r'next_cursor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType.nullable(String),
          ) as String?;
          if (valueDes == null) continue;
          result.nextCursor = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  ProductPage deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = ProductPageBuilder();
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

