//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:simian_api/src/model/product_summary.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'wishlist_list.g.dart';

/// WishlistList
///
/// Properties:
/// * [items] - Saved products, newest saved first.
@BuiltValue()
abstract class WishlistList implements Built<WishlistList, WishlistListBuilder> {
  /// Saved products, newest saved first.
  @BuiltValueField(wireName: r'items')
  BuiltList<ProductSummary> get items;

  WishlistList._();

  factory WishlistList([void updates(WishlistListBuilder b)]) = _$WishlistList;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(WishlistListBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<WishlistList> get serializer => _$WishlistListSerializer();
}

class _$WishlistListSerializer implements PrimitiveSerializer<WishlistList> {
  @override
  final Iterable<Type> types = const [WishlistList, _$WishlistList];

  @override
  final String wireName = r'WishlistList';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    WishlistList object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'items';
    yield serializers.serialize(
      object.items,
      specifiedType: const FullType(BuiltList, [FullType(ProductSummary)]),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    WishlistList object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required WishlistListBuilder result,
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
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  WishlistList deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = WishlistListBuilder();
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

