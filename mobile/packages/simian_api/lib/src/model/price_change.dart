//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:simian_api/src/model/quoted_line.dart';
import 'package:built_collection/built_collection.dart';
import 'package:simian_api/src/model/currency.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'price_change.g.dart';

/// Current lines and total of a rejected checkout; present in Problem for price_changed only.
///
/// Properties:
/// * [currency] 
/// * [lines] 
/// * [totalDisplayMinor] 
@BuiltValue()
abstract class PriceChange implements Built<PriceChange, PriceChangeBuilder> {
  @BuiltValueField(wireName: r'currency')
  Currency get currency;
  // enum currencyEnum {  EUR,  USD,  GBP,  };

  @BuiltValueField(wireName: r'lines')
  BuiltList<QuotedLine> get lines;

  @BuiltValueField(wireName: r'total_display_minor')
  int get totalDisplayMinor;

  PriceChange._();

  factory PriceChange([void updates(PriceChangeBuilder b)]) = _$PriceChange;

  @BuiltValueHook(initializeBuilder: true)
  static void _defaults(PriceChangeBuilder b) => b;

  @BuiltValueSerializer(custom: true)
  static Serializer<PriceChange> get serializer => _$PriceChangeSerializer();
}

class _$PriceChangeSerializer implements PrimitiveSerializer<PriceChange> {
  @override
  final Iterable<Type> types = const [PriceChange, _$PriceChange];

  @override
  final String wireName = r'PriceChange';

  Iterable<Object?> _serializeProperties(
    Serializers serializers,
    PriceChange object, {
    FullType specifiedType = FullType.unspecified,
  }) sync* {
    yield r'currency';
    yield serializers.serialize(
      object.currency,
      specifiedType: const FullType(Currency),
    );
    yield r'lines';
    yield serializers.serialize(
      object.lines,
      specifiedType: const FullType(BuiltList, [FullType(QuotedLine)]),
    );
    yield r'total_display_minor';
    yield serializers.serialize(
      object.totalDisplayMinor,
      specifiedType: const FullType(int),
    );
  }

  @override
  Object serialize(
    Serializers serializers,
    PriceChange object, {
    FullType specifiedType = FullType.unspecified,
  }) {
    return _serializeProperties(serializers, object, specifiedType: specifiedType).toList();
  }

  void _deserializeProperties(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
    required List<Object?> serializedList,
    required PriceChangeBuilder result,
    required List<Object?> unhandled,
  }) {
    for (var i = 0; i < serializedList.length; i += 2) {
      final key = serializedList[i] as String;
      final value = serializedList[i + 1];
      switch (key) {
        case r'currency':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(Currency),
          ) as Currency;
          result.currency = valueDes;
          break;
        case r'lines':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(BuiltList, [FullType(QuotedLine)]),
          ) as BuiltList<QuotedLine>;
          result.lines.replace(valueDes);
          break;
        case r'total_display_minor':
          final valueDes = serializers.deserialize(
            value,
            specifiedType: const FullType(int),
          ) as int;
          result.totalDisplayMinor = valueDes;
          break;
        default:
          unhandled.add(key);
          unhandled.add(value);
          break;
      }
    }
  }

  @override
  PriceChange deserialize(
    Serializers serializers,
    Object serialized, {
    FullType specifiedType = FullType.unspecified,
  }) {
    final result = PriceChangeBuilder();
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

