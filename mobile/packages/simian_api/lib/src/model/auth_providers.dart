//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'auth_providers.g.dart';

/// AuthProviders
///
/// Properties:
/// * [google] 
/// * [facebook] 
/// * [apple] 
@BuiltValue()
abstract class AuthProviders implements Built<AuthProviders, AuthProvidersBuilder> {
  @BuiltValueField(wireName: r'google')
  bool get google;

  @BuiltValueField(wireName: r'facebook')
  bool get facebook;

  @BuiltValueField(wireName: r'apple')
  bool get apple;

  AuthProviders._();

  factory AuthProviders([void updates(AuthProvidersBuilder b)]) = _$AuthProviders;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(AuthProvidersBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<AuthProviders> get serializer => _$AuthProvidersSerializer();
}

class _$AuthProvidersSerializer implements PrimitiveSerializer<AuthProviders> {
  @override
  final Iterable<Type> types = const [AuthProviders, _$AuthProviders];

  @override
  final String wireName = r'AuthProviders';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    AuthProviders object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'google';
    yield serializers.serialize(
      object.google,
      specifiedType: const FullType(bool),
    );
    yield r'facebook';
    yield serializers.serialize(
      object.facebook,
      specifiedType: const FullType(bool),
    );
    yield r'apple';
    yield serializers.serialize(
      object.apple,
      specifiedType: const FullType(bool),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    AuthProviders object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required AuthProvidersBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'google':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(bool),
          ) as bool;
          result.google = valueDes;
          break;
        case r'facebook':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(bool),
          ) as bool;
          result.facebook = valueDes;
          break;
        case r'apple':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(bool),
          ) as bool;
          result.apple = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  AuthProviders deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = AuthProvidersBuilder();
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

