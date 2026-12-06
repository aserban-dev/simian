//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'rate_limits.g.dart';

/// Per-user limits of authenticated routes (AD-14); values only lower the defaults.
///
/// Properties:
/// * [userPerMinute] 
/// * [userBurst] 
/// * [ordersPerMinute] 
/// * [reviewsPerMinute] 
@BuiltValue()
abstract class RateLimits implements Built<RateLimits, RateLimitsBuilder> {
  @BuiltValueField(wireName: r'user_per_minute')
  int get userPerMinute;

  @BuiltValueField(wireName: r'user_burst')
  int get userBurst;

  @BuiltValueField(wireName: r'orders_per_minute')
  int get ordersPerMinute;

  @BuiltValueField(wireName: r'reviews_per_minute')
  int get reviewsPerMinute;

  RateLimits._();

  factory RateLimits([void updates(RateLimitsBuilder b)]) = _$RateLimits;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(RateLimitsBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<RateLimits> get serializer => _$RateLimitsSerializer();
}

class _$RateLimitsSerializer implements PrimitiveSerializer<RateLimits> {
  @override
  final Iterable<Type> types = const [RateLimits, _$RateLimits];

  @override
  final String wireName = r'RateLimits';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    RateLimits object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'user_per_minute';
    yield serializers.serialize(
      object.userPerMinute,
      specifiedType: const FullType(int),
    );
    yield r'user_burst';
    yield serializers.serialize(
      object.userBurst,
      specifiedType: const FullType(int),
    );
    yield r'orders_per_minute';
    yield serializers.serialize(
      object.ordersPerMinute,
      specifiedType: const FullType(int),
    );
    yield r'reviews_per_minute';
    yield serializers.serialize(
      object.reviewsPerMinute,
      specifiedType: const FullType(int),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    RateLimits object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required RateLimitsBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'user_per_minute':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.userPerMinute = valueDes;
          break;
        case r'user_burst':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.userBurst = valueDes;
          break;
        case r'orders_per_minute':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.ordersPerMinute = valueDes;
          break;
        case r'reviews_per_minute':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.reviewsPerMinute = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  RateLimits deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = RateLimitsBuilder();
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

