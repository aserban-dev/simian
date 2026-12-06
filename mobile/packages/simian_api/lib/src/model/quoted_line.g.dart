// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'quoted_line.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$QuotedLine extends QuotedLine {
  @override
  final String productId;
  @override
  final int quantity;
  @override
  final int unitPriceEurMinor;
  @override
  final int unitPriceDisplayMinor;

  factory _$QuotedLine([void Function(QuotedLineBuilder)? updates]) =>
      (QuotedLineBuilder()..update(updates))._build();

  _$QuotedLine._(
      {required this.productId,
      required this.quantity,
      required this.unitPriceEurMinor,
      required this.unitPriceDisplayMinor})
      : super._();
  @override
  QuotedLine rebuild(void Function(QuotedLineBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  QuotedLineBuilder toBuilder() => QuotedLineBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is QuotedLine &&
        productId == other.productId &&
        quantity == other.quantity &&
        unitPriceEurMinor == other.unitPriceEurMinor &&
        unitPriceDisplayMinor == other.unitPriceDisplayMinor;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, productId.hashCode);
    _$hash = $jc(_$hash, quantity.hashCode);
    _$hash = $jc(_$hash, unitPriceEurMinor.hashCode);
    _$hash = $jc(_$hash, unitPriceDisplayMinor.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'QuotedLine')
          ..add('productId', productId)
          ..add('quantity', quantity)
          ..add('unitPriceEurMinor', unitPriceEurMinor)
          ..add('unitPriceDisplayMinor', unitPriceDisplayMinor))
        .toString();
  }
}

class QuotedLineBuilder implements Builder<QuotedLine, QuotedLineBuilder> {
  _$QuotedLine? _$v;

  String? _productId;
  String? get productId => _$this._productId;
  set productId(String? productId) => _$this._productId = productId;

  int? _quantity;
  int? get quantity => _$this._quantity;
  set quantity(int? quantity) => _$this._quantity = quantity;

  int? _unitPriceEurMinor;
  int? get unitPriceEurMinor => _$this._unitPriceEurMinor;
  set unitPriceEurMinor(int? unitPriceEurMinor) =>
      _$this._unitPriceEurMinor = unitPriceEurMinor;

  int? _unitPriceDisplayMinor;
  int? get unitPriceDisplayMinor => _$this._unitPriceDisplayMinor;
  set unitPriceDisplayMinor(int? unitPriceDisplayMinor) =>
      _$this._unitPriceDisplayMinor = unitPriceDisplayMinor;

  QuotedLineBuilder() {
    QuotedLine._defaults(this);
  }

  QuotedLineBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _productId = $v.productId;
      _quantity = $v.quantity;
      _unitPriceEurMinor = $v.unitPriceEurMinor;
      _unitPriceDisplayMinor = $v.unitPriceDisplayMinor;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(QuotedLine other) {
    _$v = other as _$QuotedLine;
  }

  @override
  void update(void Function(QuotedLineBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  QuotedLine build() => _build();

  _$QuotedLine _build() {
    final _$result = _$v ??
        _$QuotedLine._(
          productId: BuiltValueNullFieldError.checkNotNull(
              productId, r'QuotedLine', 'productId'),
          quantity: BuiltValueNullFieldError.checkNotNull(
              quantity, r'QuotedLine', 'quantity'),
          unitPriceEurMinor: BuiltValueNullFieldError.checkNotNull(
              unitPriceEurMinor, r'QuotedLine', 'unitPriceEurMinor'),
          unitPriceDisplayMinor: BuiltValueNullFieldError.checkNotNull(
              unitPriceDisplayMinor, r'QuotedLine', 'unitPriceDisplayMinor'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
