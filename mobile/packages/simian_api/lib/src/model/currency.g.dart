// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'currency.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

const Currency _$EUR = const Currency._('EUR');
const Currency _$USD = const Currency._('USD');
const Currency _$GBP = const Currency._('GBP');
const Currency _$unknownDefaultOpenApi =
    const Currency._('unknownDefaultOpenApi');

Currency _$valueOf(String name) {
  switch (name) {
    case 'EUR':
      return _$EUR;
    case 'USD':
      return _$USD;
    case 'GBP':
      return _$GBP;
    case 'unknownDefaultOpenApi':
      return _$unknownDefaultOpenApi;
    default:
      return _$unknownDefaultOpenApi;
  }
}

final BuiltSet<Currency> _$values = BuiltSet<Currency>(const <Currency>[
  _$EUR,
  _$USD,
  _$GBP,
  _$unknownDefaultOpenApi,
]);

class _$CurrencyMeta {
  const _$CurrencyMeta();
  Currency get EUR => _$EUR;
  Currency get USD => _$USD;
  Currency get GBP => _$GBP;
  Currency get unknownDefaultOpenApi => _$unknownDefaultOpenApi;
  Currency valueOf(String name) => _$valueOf(name);
  BuiltSet<Currency> get values => _$values;
}

abstract class _$CurrencyMixin {
  // ignore: non_constant_identifier_names
  _$CurrencyMeta get Currency => const _$CurrencyMeta();
}

Serializer<Currency> _$currencySerializer = _$CurrencySerializer();

class _$CurrencySerializer implements PrimitiveSerializer<Currency> {
  static const Map<String, Object> _toWire = const <String, Object>{
    'EUR': 'EUR',
    'USD': 'USD',
    'GBP': 'GBP',
    'unknownDefaultOpenApi': 'unknown_default_open_api',
  };
  static const Map<Object, String> _fromWire = const <Object, String>{
    'EUR': 'EUR',
    'USD': 'USD',
    'GBP': 'GBP',
    'unknown_default_open_api': 'unknownDefaultOpenApi',
  };

  @override
  final Iterable<Type> types = const <Type>[Currency];
  @override
  final String wireName = 'Currency';

  @override
  Object serialize(Serializers serializers, Currency object,
          {FullType specifiedType = FullType.unspecified}) =>
      _toWire[object.name] ?? object.name;

  @override
  Currency deserialize(Serializers serializers, Object serialized,
          {FullType specifiedType = FullType.unspecified}) =>
      Currency.valueOf(
          _fromWire[serialized] ?? (serialized is String ? serialized : ''));
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
