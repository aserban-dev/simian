//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'problem_code.g.dart';

class ProblemCode extends EnumClass {

  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'unauthenticated')
  static const ProblemCode unauthenticated = _$unauthenticated;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'integrity_required')
  static const ProblemCode integrityRequired = _$integrityRequired;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'not_found')
  static const ProblemCode notFound = _$notFound;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'validation_failed')
  static const ProblemCode validationFailed = _$validationFailed;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'price_changed')
  static const ProblemCode priceChanged = _$priceChanged;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'card_declined')
  static const ProblemCode cardDeclined = _$cardDeclined;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'geocode_no_match')
  static const ProblemCode geocodeNoMatch = _$geocodeNoMatch;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'rate_limited')
  static const ProblemCode rateLimited = _$rateLimited;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'unavailable')
  static const ProblemCode unavailable = _$unavailable;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'internal')
  static const ProblemCode internal = _$internal;
  /// Closed set of error codes (AD-12, ADR 0037). Clients map unknown values to the generic error.
  @BuiltValueEnumConst(wireName: r'unknown_default_open_api', fallback: true)
  static const ProblemCode unknownDefaultOpenApi = _$unknownDefaultOpenApi;

  static Serializer<ProblemCode> get serializer => _$problemCodeSerializer;

  const ProblemCode._(String name): super(name);

  static BuiltSet<ProblemCode> get values => _$values;
  static ProblemCode valueOf(String name) => _$valueOf(name);
}

/// Optionally, enum_class can generate a mixin to go with your enum for use
/// with Angular. It exposes your enum constants as getters. So, if you mix it
/// in to your Dart component class, the values become available to the
/// corresponding Angular template.
///
/// Trigger mixin generation by writing a line like this one next to your enum.
abstract class ProblemCodeMixin = Object with _$ProblemCodeMixin;

