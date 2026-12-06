//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/reviews_config.dart';
import 'package:simian_api/src/model/auth_config.dart';
import 'package:simian_api/src/model/feature_switch.dart';
import 'package:simian_api/src/model/rate_limits.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'client_config.g.dart';

/// Client kill switches and limits (AD-15). Each dotted flag key is the JSON path of its value, e.g. auth.providers.apple. Limits can only be lowered below the AD-14 defaults. 
///
/// Properties:
/// * [auth] 
/// * [maps] 
/// * [push] 
/// * [tips] 
/// * [reviews] 
/// * [images] 
/// * [integrity] 
/// * [ratelimit] 
@BuiltValue()
abstract class ClientConfig implements Built<ClientConfig, ClientConfigBuilder> {
  @BuiltValueField(wireName: r'auth')
  AuthConfig get auth;

  @BuiltValueField(wireName: r'maps')
  FeatureSwitch get maps;

  @BuiltValueField(wireName: r'push')
  FeatureSwitch get push;

  @BuiltValueField(wireName: r'tips')
  FeatureSwitch get tips;

  @BuiltValueField(wireName: r'reviews')
  ReviewsConfig get reviews;

  @BuiltValueField(wireName: r'images')
  FeatureSwitch get images;

  @BuiltValueField(wireName: r'integrity')
  FeatureSwitch get integrity;

  @BuiltValueField(wireName: r'ratelimit')
  RateLimits get ratelimit;

  ClientConfig._();

  factory ClientConfig([void updates(ClientConfigBuilder b)]) = _$ClientConfig;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(ClientConfigBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<ClientConfig> get serializer => _$ClientConfigSerializer();
}

class _$ClientConfigSerializer implements PrimitiveSerializer<ClientConfig> {
  @override
  final Iterable<Type> types = const [ClientConfig, _$ClientConfig];

  @override
  final String wireName = r'ClientConfig';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    ClientConfig object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'auth';
    yield serializers.serialize(
      object.auth,
      specifiedType: const FullType(AuthConfig),
    );
    yield r'maps';
    yield serializers.serialize(
      object.maps,
      specifiedType: const FullType(FeatureSwitch),
    );
    yield r'push';
    yield serializers.serialize(
      object.push,
      specifiedType: const FullType(FeatureSwitch),
    );
    yield r'tips';
    yield serializers.serialize(
      object.tips,
      specifiedType: const FullType(FeatureSwitch),
    );
    yield r'reviews';
    yield serializers.serialize(
      object.reviews,
      specifiedType: const FullType(ReviewsConfig),
    );
    yield r'images';
    yield serializers.serialize(
      object.images,
      specifiedType: const FullType(FeatureSwitch),
    );
    yield r'integrity';
    yield serializers.serialize(
      object.integrity,
      specifiedType: const FullType(FeatureSwitch),
    );
    yield r'ratelimit';
    yield serializers.serialize(
      object.ratelimit,
      specifiedType: const FullType(RateLimits),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    ClientConfig object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required ClientConfigBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'auth':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(AuthConfig),
          ) as AuthConfig;
          result.auth.replace(valueDes);
          break;
        case r'maps':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(FeatureSwitch),
          ) as FeatureSwitch;
          result.maps.replace(valueDes);
          break;
        case r'push':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(FeatureSwitch),
          ) as FeatureSwitch;
          result.push.replace(valueDes);
          break;
        case r'tips':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(FeatureSwitch),
          ) as FeatureSwitch;
          result.tips.replace(valueDes);
          break;
        case r'reviews':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(ReviewsConfig),
          ) as ReviewsConfig;
          result.reviews.replace(valueDes);
          break;
        case r'images':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(FeatureSwitch),
          ) as FeatureSwitch;
          result.images.replace(valueDes);
          break;
        case r'integrity':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(FeatureSwitch),
          ) as FeatureSwitch;
          result.integrity.replace(valueDes);
          break;
        case r'ratelimit':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(RateLimits),
          ) as RateLimits;
          result.ratelimit.replace(valueDes);
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  ClientConfig deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = ClientConfigBuilder();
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

