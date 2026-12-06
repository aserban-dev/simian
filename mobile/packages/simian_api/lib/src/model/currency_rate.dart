//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/currency.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'currency_rate.g.dart';

/// Exchange rate of one display currency (ADR 0030).
///
/// Properties:
/// * [code] 
/// * [ratePpm] - Target-currency minor units per one EUR minor unit, times 1000000 (EUR is 1000000).
/// * [minorDigits] - Digits of the minor unit (2 for EUR, USD and GBP).
@BuiltValue()
abstract class CurrencyRate implements Built<CurrencyRate, CurrencyRateBuilder> {
  @BuiltValueField(wireName: r'code')
  Currency get code;
  // enum codeEnum {  EUR,  USD,  GBP,  };

  /// Target-currency minor units per one EUR minor unit, times 1000000 (EUR is 1000000).
  @BuiltValueField(wireName: r'rate_ppm')
  int get ratePpm;

  /// Digits of the minor unit (2 for EUR, USD and GBP).
  @BuiltValueField(wireName: r'minor_digits')
  int get minorDigits;

  CurrencyRate._();

  factory CurrencyRate([void updates(CurrencyRateBuilder b)]) = _$CurrencyRate;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(CurrencyRateBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<CurrencyRate> get serializer => _$CurrencyRateSerializer();
}

class _$CurrencyRateSerializer implements PrimitiveSerializer<CurrencyRate> {
  @override
  final Iterable<Type> types = const [CurrencyRate, _$CurrencyRate];

  @override
  final String wireName = r'CurrencyRate';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    CurrencyRate object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'code';
    yield serializers.serialize(
      object.code,
      specifiedType: const FullType(Currency),
    );
    yield r'rate_ppm';
    yield serializers.serialize(
      object.ratePpm,
      specifiedType: const FullType(int),
    );
    yield r'minor_digits';
    yield serializers.serialize(
      object.minorDigits,
      specifiedType: const FullType(int),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    CurrencyRate object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required CurrencyRateBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'code':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(Currency),
          ) as Currency;
          result.code = valueDes;
          break;
        case r'rate_ppm':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.ratePpm = valueDes;
          break;
        case r'minor_digits':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.minorDigits = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  CurrencyRate deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = CurrencyRateBuilder();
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

