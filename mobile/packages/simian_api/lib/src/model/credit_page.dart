//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:simian_api/src/model/credit_item.dart';
import 'package:simian_api/src/model/credit_source.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'credit_page.g.dart';

/// CreditPage
///
/// Properties:
/// * [sources] - All distinct source and licence pairs, repeated on every page.
/// * [items] 
/// * [nextCursor] - Opaque cursor of the next page; null on the last page.
@BuiltValue()
abstract class CreditPage implements Built<CreditPage, CreditPageBuilder> {
  /// All distinct source and licence pairs, repeated on every page.
  @BuiltValueField(wireName: r'sources')
  BuiltList<CreditSource> get sources;

  @BuiltValueField(wireName: r'items')
  BuiltList<CreditItem> get items;

  /// Opaque cursor of the next page; null on the last page.
  @BuiltValueField(wireName: r'next_cursor')
  String? get nextCursor;

  CreditPage._();

  factory CreditPage([void updates(CreditPageBuilder b)]) = _$CreditPage;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(CreditPageBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<CreditPage> get serializer => _$CreditPageSerializer();
}

class _$CreditPageSerializer implements PrimitiveSerializer<CreditPage> {
  @override
  final Iterable<Type> types = const [CreditPage, _$CreditPage];

  @override
  final String wireName = r'CreditPage';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    CreditPage object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'sources';
    yield serializers.serialize(
      object.sources,
      specifiedType: const FullType(BuiltList, [FullType(CreditSource)]),
    );
    yield r'items';
    yield serializers.serialize(
      object.items,
      specifiedType: const FullType(BuiltList, [FullType(CreditItem)]),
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
    CreditPage object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required CreditPageBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'sources':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(CreditSource)]),
          ) as BuiltList<CreditSource>;
          result.sources.replace(valueDes);
          break;
        case r'items':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(CreditItem)]),
          ) as BuiltList<CreditItem>;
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
  CreditPage deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = CreditPageBuilder();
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

