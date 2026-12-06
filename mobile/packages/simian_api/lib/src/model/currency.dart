//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'currency.g.dart';

class Currency extends EnumClass {

  /// Display currency; prices are stored in euro cents.
  @BuiltValueEnumConst(wireName: r'EUR')
  static const Currency EUR = _$EUR;
  /// Display currency; prices are stored in euro cents.
  @BuiltValueEnumConst(wireName: r'USD')
  static const Currency USD = _$USD;
  /// Display currency; prices are stored in euro cents.
  @BuiltValueEnumConst(wireName: r'GBP')
  static const Currency GBP = _$GBP;
  /// Display currency; prices are stored in euro cents.
  @BuiltValueEnumConst(wireName: r'unknown_default_open_api', fallback: true)
  static const Currency unknownDefaultOpenApi = _$unknownDefaultOpenApi;

  static Serializer<Currency> get serializer => _$currencySerializer;

  const Currency._(String name): super(name);

  static BuiltSet<Currency> get values => _$values;
  static Currency valueOf(String name) => _$valueOf(name);
}

/// Optionally, enum_class can generate a mixin to go with your enum for use
/// with Angular. It exposes your enum constants as getters. So, if you mix it
/// in to your Dart component class, the values become available to the
/// corresponding Angular template.
///
/// Trigger mixin generation by writing a line like this one next to your enum.
abstract class CurrencyMixin = Object with _$CurrencyMixin;

