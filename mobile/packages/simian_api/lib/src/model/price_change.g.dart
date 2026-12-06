// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'price_change.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$PriceChange extends PriceChange {
  @override
  final Currency currency;
  @override
  final BuiltList<QuotedLine> lines;
  @override
  final int totalDisplayMinor;

  factory _$PriceChange([void Function(PriceChangeBuilder)? updates]) =>
      (PriceChangeBuilder()..update(updates))._build();

  _$PriceChange._(
      {required this.currency,
      required this.lines,
      required this.totalDisplayMinor})
      : super._();
  @override
  PriceChange rebuild(void Function(PriceChangeBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  PriceChangeBuilder toBuilder() => PriceChangeBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is PriceChange &&
        currency == other.currency &&
        lines == other.lines &&
        totalDisplayMinor == other.totalDisplayMinor;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, currency.hashCode);
    _$hash = $jc(_$hash, lines.hashCode);
    _$hash = $jc(_$hash, totalDisplayMinor.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'PriceChange')
          ..add('currency', currency)
          ..add('lines', lines)
          ..add('totalDisplayMinor', totalDisplayMinor))
        .toString();
  }
}

class PriceChangeBuilder implements Builder<PriceChange, PriceChangeBuilder> {
  _$PriceChange? _$v;

  Currency? _currency;
  Currency? get currency => _$this._currency;
  set currency(Currency? currency) => _$this._currency = currency;

  ListBuilder<QuotedLine>? _lines;
  ListBuilder<QuotedLine> get lines =>
      _$this._lines ??= ListBuilder<QuotedLine>();
  set lines(ListBuilder<QuotedLine>? lines) => _$this._lines = lines;

  int? _totalDisplayMinor;
  int? get totalDisplayMinor => _$this._totalDisplayMinor;
  set totalDisplayMinor(int? totalDisplayMinor) =>
      _$this._totalDisplayMinor = totalDisplayMinor;

  PriceChangeBuilder() {
    PriceChange._defaults(this);
  }

  PriceChangeBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _currency = $v.currency;
      _lines = $v.lines.toBuilder();
      _totalDisplayMinor = $v.totalDisplayMinor;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(PriceChange other) {
    _$v = other as _$PriceChange;
  }

  @override
  void update(void Function(PriceChangeBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  PriceChange build() => _build();

  _$PriceChange _build() {
    _$PriceChange _$result;
    try {
      _$result = _$v ??
          _$PriceChange._(
            currency: BuiltValueNullFieldError.checkNotNull(
                currency, r'PriceChange', 'currency'),
            lines: lines.build(),
            totalDisplayMinor: BuiltValueNullFieldError.checkNotNull(
                totalDisplayMinor, r'PriceChange', 'totalDisplayMinor'),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'lines';
        lines.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'PriceChange', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
