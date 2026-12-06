// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'problem_code.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

const ProblemCode _$unauthenticated = const ProblemCode._('unauthenticated');
const ProblemCode _$integrityRequired =
    const ProblemCode._('integrityRequired');
const ProblemCode _$notFound = const ProblemCode._('notFound');
const ProblemCode _$validationFailed = const ProblemCode._('validationFailed');
const ProblemCode _$priceChanged = const ProblemCode._('priceChanged');
const ProblemCode _$cardDeclined = const ProblemCode._('cardDeclined');
const ProblemCode _$geocodeNoMatch = const ProblemCode._('geocodeNoMatch');
const ProblemCode _$rateLimited = const ProblemCode._('rateLimited');
const ProblemCode _$unavailable = const ProblemCode._('unavailable');
const ProblemCode _$internal = const ProblemCode._('internal');
const ProblemCode _$unknownDefaultOpenApi =
    const ProblemCode._('unknownDefaultOpenApi');

ProblemCode _$valueOf(String name) {
  switch (name) {
    case 'unauthenticated':
      return _$unauthenticated;
    case 'integrityRequired':
      return _$integrityRequired;
    case 'notFound':
      return _$notFound;
    case 'validationFailed':
      return _$validationFailed;
    case 'priceChanged':
      return _$priceChanged;
    case 'cardDeclined':
      return _$cardDeclined;
    case 'geocodeNoMatch':
      return _$geocodeNoMatch;
    case 'rateLimited':
      return _$rateLimited;
    case 'unavailable':
      return _$unavailable;
    case 'internal':
      return _$internal;
    case 'unknownDefaultOpenApi':
      return _$unknownDefaultOpenApi;
    default:
      return _$unknownDefaultOpenApi;
  }
}

final BuiltSet<ProblemCode> _$values =
    BuiltSet<ProblemCode>(const <ProblemCode>[
  _$unauthenticated,
  _$integrityRequired,
  _$notFound,
  _$validationFailed,
  _$priceChanged,
  _$cardDeclined,
  _$geocodeNoMatch,
  _$rateLimited,
  _$unavailable,
  _$internal,
  _$unknownDefaultOpenApi,
]);

class _$ProblemCodeMeta {
  const _$ProblemCodeMeta();
  ProblemCode get unauthenticated => _$unauthenticated;
  ProblemCode get integrityRequired => _$integrityRequired;
  ProblemCode get notFound => _$notFound;
  ProblemCode get validationFailed => _$validationFailed;
  ProblemCode get priceChanged => _$priceChanged;
  ProblemCode get cardDeclined => _$cardDeclined;
  ProblemCode get geocodeNoMatch => _$geocodeNoMatch;
  ProblemCode get rateLimited => _$rateLimited;
  ProblemCode get unavailable => _$unavailable;
  ProblemCode get internal => _$internal;
  ProblemCode get unknownDefaultOpenApi => _$unknownDefaultOpenApi;
  ProblemCode valueOf(String name) => _$valueOf(name);
  BuiltSet<ProblemCode> get values => _$values;
}

abstract class _$ProblemCodeMixin {
  // ignore: non_constant_identifier_names
  _$ProblemCodeMeta get ProblemCode => const _$ProblemCodeMeta();
}

Serializer<ProblemCode> _$problemCodeSerializer = _$ProblemCodeSerializer();

class _$ProblemCodeSerializer implements PrimitiveSerializer<ProblemCode> {
  static const Map<String, Object> _toWire = const <String, Object>{
    'unauthenticated': 'unauthenticated',
    'integrityRequired': 'integrity_required',
    'notFound': 'not_found',
    'validationFailed': 'validation_failed',
    'priceChanged': 'price_changed',
    'cardDeclined': 'card_declined',
    'geocodeNoMatch': 'geocode_no_match',
    'rateLimited': 'rate_limited',
    'unavailable': 'unavailable',
    'internal': 'internal',
    'unknownDefaultOpenApi': 'unknown_default_open_api',
  };
  static const Map<Object, String> _fromWire = const <Object, String>{
    'unauthenticated': 'unauthenticated',
    'integrity_required': 'integrityRequired',
    'not_found': 'notFound',
    'validation_failed': 'validationFailed',
    'price_changed': 'priceChanged',
    'card_declined': 'cardDeclined',
    'geocode_no_match': 'geocodeNoMatch',
    'rate_limited': 'rateLimited',
    'unavailable': 'unavailable',
    'internal': 'internal',
    'unknown_default_open_api': 'unknownDefaultOpenApi',
  };

  @override
  final Iterable<Type> types = const <Type>[ProblemCode];
  @override
  final String wireName = 'ProblemCode';

  @override
  Object serialize(Serializers serializers, ProblemCode object,
          {FullType specifiedType = FullType.unspecified}) =>
      _toWire[object.name] ?? object.name;

  @override
  ProblemCode deserialize(Serializers serializers, Object serialized,
          {FullType specifiedType = FullType.unspecified}) =>
      ProblemCode.valueOf(
          _fromWire[serialized] ?? (serialized is String ? serialized : ''));
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
