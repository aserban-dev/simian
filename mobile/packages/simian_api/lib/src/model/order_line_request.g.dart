// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_line_request.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$OrderLineRequest extends OrderLineRequest {
  @override
  final String productId;
  @override
  final int quantity;

  factory _$OrderLineRequest(
          [void Function(OrderLineRequestBuilder)? updates]) =>
      (OrderLineRequestBuilder()..update(updates))._build();

  _$OrderLineRequest._({required this.productId, required this.quantity})
      : super._();
  @override
  OrderLineRequest rebuild(void Function(OrderLineRequestBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  OrderLineRequestBuilder toBuilder() =>
      OrderLineRequestBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is OrderLineRequest &&
        productId == other.productId &&
        quantity == other.quantity;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, productId.hashCode);
    _$hash = $jc(_$hash, quantity.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'OrderLineRequest')
          ..add('productId', productId)
          ..add('quantity', quantity))
        .toString();
  }
}

class OrderLineRequestBuilder
    implements Builder<OrderLineRequest, OrderLineRequestBuilder> {
  _$OrderLineRequest? _$v;

  String? _productId;
  String? get productId => _$this._productId;
  set productId(String? productId) => _$this._productId = productId;

  int? _quantity;
  int? get quantity => _$this._quantity;
  set quantity(int? quantity) => _$this._quantity = quantity;

  OrderLineRequestBuilder() {
    OrderLineRequest._defaults(this);
  }

  OrderLineRequestBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _productId = $v.productId;
      _quantity = $v.quantity;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(OrderLineRequest other) {
    _$v = other as _$OrderLineRequest;
  }

  @override
  void update(void Function(OrderLineRequestBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  OrderLineRequest build() => _build();

  _$OrderLineRequest _build() {
    final _$result = _$v ??
        _$OrderLineRequest._(
          productId: BuiltValueNullFieldError.checkNotNull(
              productId, r'OrderLineRequest', 'productId'),
          quantity: BuiltValueNullFieldError.checkNotNull(
              quantity, r'OrderLineRequest', 'quantity'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
