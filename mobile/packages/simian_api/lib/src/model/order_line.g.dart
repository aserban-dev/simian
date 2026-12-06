// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_line.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$OrderLine extends OrderLine {
  @override
  final String productId;
  @override
  final String title;
  @override
  final CdnImage? image;
  @override
  final int quantity;
  @override
  final int unitPriceEurMinor;
  @override
  final int unitPriceDisplayMinor;

  factory _$OrderLine([void Function(OrderLineBuilder)? updates]) =>
      (OrderLineBuilder()..update(updates))._build();

  _$OrderLine._(
      {required this.productId,
      required this.title,
      this.image,
      required this.quantity,
      required this.unitPriceEurMinor,
      required this.unitPriceDisplayMinor})
      : super._();
  @override
  OrderLine rebuild(void Function(OrderLineBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  OrderLineBuilder toBuilder() => OrderLineBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is OrderLine &&
        productId == other.productId &&
        title == other.title &&
        image == other.image &&
        quantity == other.quantity &&
        unitPriceEurMinor == other.unitPriceEurMinor &&
        unitPriceDisplayMinor == other.unitPriceDisplayMinor;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, productId.hashCode);
    _$hash = $jc(_$hash, title.hashCode);
    _$hash = $jc(_$hash, image.hashCode);
    _$hash = $jc(_$hash, quantity.hashCode);
    _$hash = $jc(_$hash, unitPriceEurMinor.hashCode);
    _$hash = $jc(_$hash, unitPriceDisplayMinor.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'OrderLine')
          ..add('productId', productId)
          ..add('title', title)
          ..add('image', image)
          ..add('quantity', quantity)
          ..add('unitPriceEurMinor', unitPriceEurMinor)
          ..add('unitPriceDisplayMinor', unitPriceDisplayMinor))
        .toString();
  }
}

class OrderLineBuilder implements Builder<OrderLine, OrderLineBuilder> {
  _$OrderLine? _$v;

  String? _productId;
  String? get productId => _$this._productId;
  set productId(String? productId) => _$this._productId = productId;

  String? _title;
  String? get title => _$this._title;
  set title(String? title) => _$this._title = title;

  CdnImageBuilder? _image;
  CdnImageBuilder get image => _$this._image ??= CdnImageBuilder();
  set image(CdnImageBuilder? image) => _$this._image = image;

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

  OrderLineBuilder() {
    OrderLine._defaults(this);
  }

  OrderLineBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _productId = $v.productId;
      _title = $v.title;
      _image = $v.image?.toBuilder();
      _quantity = $v.quantity;
      _unitPriceEurMinor = $v.unitPriceEurMinor;
      _unitPriceDisplayMinor = $v.unitPriceDisplayMinor;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(OrderLine other) {
    _$v = other as _$OrderLine;
  }

  @override
  void update(void Function(OrderLineBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  OrderLine build() => _build();

  _$OrderLine _build() {
    _$OrderLine _$result;
    try {
      _$result = _$v ??
          _$OrderLine._(
            productId: BuiltValueNullFieldError.checkNotNull(
                productId, r'OrderLine', 'productId'),
            title: BuiltValueNullFieldError.checkNotNull(
                title, r'OrderLine', 'title'),
            image: _image?.build(),
            quantity: BuiltValueNullFieldError.checkNotNull(
                quantity, r'OrderLine', 'quantity'),
            unitPriceEurMinor: BuiltValueNullFieldError.checkNotNull(
                unitPriceEurMinor, r'OrderLine', 'unitPriceEurMinor'),
            unitPriceDisplayMinor: BuiltValueNullFieldError.checkNotNull(
                unitPriceDisplayMinor, r'OrderLine', 'unitPriceDisplayMinor'),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'image';
        _image?.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'OrderLine', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
