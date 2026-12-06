//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/auth_providers.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'auth_config.g.dart';

/// AuthConfig
///
/// Properties:
/// * [enabled] - Off runs the app as a guest with no Firebase Auth call.
/// * [providers] 
@BuiltValue()
abstract class AuthConfig implements Built<AuthConfig, AuthConfigBuilder> {
  /// Off runs the app as a guest with no Firebase Auth call.
  @BuiltValueField(wireName: r'enabled')
  bool get enabled;

  @BuiltValueField(wireName: r'providers')
  AuthProviders get providers;

  AuthConfig._();

  factory AuthConfig([void updates(AuthConfigBuilder b)]) = _$AuthConfig;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(AuthConfigBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<AuthConfig> get serializer => _$AuthConfigSerializer();
}

class _$AuthConfigSerializer implements PrimitiveSerializer<AuthConfig> {
  @override
  final Iterable<Type> types = const [AuthConfig, _$AuthConfig];

  @override
  final String wireName = r'AuthConfig';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    AuthConfig object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'enabled';
    yield serializers.serialize(
      object.enabled,
      specifiedType: const FullType(bool),
    );
    yield r'providers';
    yield serializers.serialize(
      object.providers,
      specifiedType: const FullType(AuthProviders),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    AuthConfig object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required AuthConfigBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'enabled':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(bool),
          ) as bool;
          result.enabled = valueDes;
          break;
        case r'providers':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(AuthProviders),
          ) as AuthProviders;
          result.providers.replace(valueDes);
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  AuthConfig deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = AuthConfigBuilder();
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

