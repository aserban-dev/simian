//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/language.dart';
import 'package:simian_api/src/model/currency.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'me_patch.g.dart';

/// Preferences to change; send at least one.
///
/// Properties:
/// * [language] 
/// * [currency] 
/// * [notificationsEnabled] 
@BuiltValue()
abstract class MePatch implements Built<MePatch, MePatchBuilder> {
  @BuiltValueField(wireName: r'language')
  Language? get language;
  // enum languageEnum {  en,  es,  };

  @BuiltValueField(wireName: r'currency')
  Currency? get currency;
  // enum currencyEnum {  EUR,  USD,  GBP,  };

  @BuiltValueField(wireName: r'notifications_enabled')
  bool? get notificationsEnabled;

  MePatch._();

  factory MePatch([void updates(MePatchBuilder b)]) = _$MePatch;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(MePatchBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<MePatch> get serializer => _$MePatchSerializer();
}

class _$MePatchSerializer implements PrimitiveSerializer<MePatch> {
  @override
  final Iterable<Type> types = const [MePatch, _$MePatch];

  @override
  final String wireName = r'MePatch';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    MePatch object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    if (object.language != null) {
      yield r'language';
      yield serializers.serialize(
        object.language,
        specifiedType: const FullType(Language),
      );
    }
    if (object.currency != null) {
      yield r'currency';
      yield serializers.serialize(
        object.currency,
        specifiedType: const FullType(Currency),
      );
    }
    if (object.notificationsEnabled != null) {
      yield r'notifications_enabled';
      yield serializers.serialize(
        object.notificationsEnabled,
        specifiedType: const FullType(bool),
      );
    }
  }

  @override
  Object serialize(
    Serializers serializers,
    MePatch object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required MePatchBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'language':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(Language),
          ) as Language;
          result.language = valueDes;
          break;
        case r'currency':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(Currency),
          ) as Currency;
          result.currency = valueDes;
          break;
        case r'notifications_enabled':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(bool),
          ) as bool;
          result.notificationsEnabled = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  MePatch deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = MePatchBuilder();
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

