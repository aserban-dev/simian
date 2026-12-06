//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'device_token.g.dart';

/// A push (FCM) registration token of one app install; platform-neutral.
///
/// Properties:
/// * [token] 
@BuiltValue()
abstract class DeviceToken implements Built<DeviceToken, DeviceTokenBuilder> {
  @BuiltValueField(wireName: r'token')
  String get token;

  DeviceToken._();

  factory DeviceToken([void updates(DeviceTokenBuilder b)]) = _$DeviceToken;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(DeviceTokenBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<DeviceToken> get serializer => _$DeviceTokenSerializer();
}

class _$DeviceTokenSerializer implements PrimitiveSerializer<DeviceToken> {
  @override
  final Iterable<Type> types = const [DeviceToken, _$DeviceToken];

  @override
  final String wireName = r'DeviceToken';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    DeviceToken object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'token';
    yield serializers.serialize(
      object.token,
      specifiedType: const FullType(String),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    DeviceToken object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required DeviceTokenBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'token':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(String),
          ) as String;
          result.token = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  DeviceToken deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = DeviceTokenBuilder();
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

