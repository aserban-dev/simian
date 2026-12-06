//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'credit_source.g.dart';

/// CreditSource
///
/// Properties:
/// * [source_] - Image source name.
/// * [license] - Licence the source's images are used under.
@BuiltValue()
abstract class CreditSource implements Built<CreditSource, CreditSourceBuilder> {
  /// Image source name.
  @BuiltValueField(wireName: r'source')
  String get source_;

  /// Licence the source's images are used under.
  @BuiltValueField(wireName: r'license')
  String get license;

  CreditSource._();

  factory CreditSource([void updates(CreditSourceBuilder b)]) = _$CreditSource;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(CreditSourceBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<CreditSource> get serializer => _$CreditSourceSerializer();
}

class _$CreditSourceSerializer implements PrimitiveSerializer<CreditSource> {
  @override
  final Iterable<Type> types = const [CreditSource, _$CreditSource];

  @override
  final String wireName = r'CreditSource';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    CreditSource object, {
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
  }

  @override
  Object serialize(
    Serializers serializers,
    CreditSource object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required CreditSourceBuilder result,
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
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  CreditSource deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = CreditSourceBuilder();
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

