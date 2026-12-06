// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'currency_rate.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$CurrencyRate extends CurrencyRate {
  @override
  final Currency code;
  @override
  final int ratePpm;
  @override
  final int minorDigits;

  factory _$CurrencyRate([void Function(CurrencyRateBuilder)? updates]) =>
      (CurrencyRateBuilder()..update(updates))._build();

  _$CurrencyRate._(
      {required this.code, required this.ratePpm, required this.minorDigits})
      : super._();
  @override
  CurrencyRate rebuild(void Function(CurrencyRateBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  CurrencyRateBuilder toBuilder() => CurrencyRateBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is CurrencyRate &&
        code == other.code &&
        ratePpm == other.ratePpm &&
        minorDigits == other.minorDigits;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, code.hashCode);
    _$hash = $jc(_$hash, ratePpm.hashCode);
    _$hash = $jc(_$hash, minorDigits.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'CurrencyRate')
          ..add('code', code)
          ..add('ratePpm', ratePpm)
          ..add('minorDigits', minorDigits))
        .toString();
  }
}

class CurrencyRateBuilder
    implements Builder<CurrencyRate, CurrencyRateBuilder> {
  _$CurrencyRate? _$v;

  Currency? _code;
  Currency? get code => _$this._code;
  set code(Currency? code) => _$this._code = code;

  int? _ratePpm;
  int? get ratePpm => _$this._ratePpm;
  set ratePpm(int? ratePpm) => _$this._ratePpm = ratePpm;

  int? _minorDigits;
  int? get minorDigits => _$this._minorDigits;
  set minorDigits(int? minorDigits) => _$this._minorDigits = minorDigits;

  CurrencyRateBuilder() {
    CurrencyRate._defaults(this);
  }

  CurrencyRateBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _code = $v.code;
      _ratePpm = $v.ratePpm;
      _minorDigits = $v.minorDigits;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(CurrencyRate other) {
    _$v = other as _$CurrencyRate;
  }

  @override
  void update(void Function(CurrencyRateBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  CurrencyRate build() => _build();

  _$CurrencyRate _build() {
    final _$result = _$v ??
        _$CurrencyRate._(
          code: BuiltValueNullFieldError.checkNotNull(
              code, r'CurrencyRate', 'code'),
          ratePpm: BuiltValueNullFieldError.checkNotNull(
              ratePpm, r'CurrencyRate', 'ratePpm'),
          minorDigits: BuiltValueNullFieldError.checkNotNull(
              minorDigits, r'CurrencyRate', 'minorDigits'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
