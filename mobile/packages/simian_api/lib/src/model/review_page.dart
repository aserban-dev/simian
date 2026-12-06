//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/review.dart';
import 'package:built_collection/built_collection.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'review_page.g.dart';

/// ReviewPage
///
/// Properties:
/// * [items] 
/// * [nextCursor] - Opaque cursor of the next page; null on the last page.
@BuiltValue()
abstract class ReviewPage implements Built<ReviewPage, ReviewPageBuilder> {
  @BuiltValueField(wireName: r'items')
  BuiltList<Review> get items;

  /// Opaque cursor of the next page; null on the last page.
  @BuiltValueField(wireName: r'next_cursor')
  String? get nextCursor;

  ReviewPage._();

  factory ReviewPage([void updates(ReviewPageBuilder b)]) = _$ReviewPage;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(ReviewPageBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<ReviewPage> get serializer => _$ReviewPageSerializer();
}

class _$ReviewPageSerializer implements PrimitiveSerializer<ReviewPage> {
  @override
  final Iterable<Type> types = const [ReviewPage, _$ReviewPage];

  @override
  final String wireName = r'ReviewPage';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    ReviewPage object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'items';
    yield serializers.serialize(
      object.items,
      specifiedType: const FullType(BuiltList, [FullType(Review)]),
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
    ReviewPage object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required ReviewPageBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'items':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(Review)]),
          ) as BuiltList<Review>;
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
  ReviewPage deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = ReviewPageBuilder();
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

