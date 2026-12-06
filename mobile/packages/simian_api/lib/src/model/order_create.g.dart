// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_create.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$OrderCreate extends OrderCreate {
  @override
  final Currency currency;
  @override
  final int displayedTotalMinor;
  @override
  final PlayCardId playCardId;
  @override
  final String addressId;
  @override
  final BuiltList<OrderLineRequest> lines;

  factory _$OrderCreate([void Function(OrderCreateBuilder)? updates]) =>
      (OrderCreateBuilder()..update(updates))._build();

  _$OrderCreate._(
      {required this.currency,
      required this.displayedTotalMinor,
      required this.playCardId,
      required this.addressId,
      required this.lines})
      : super._();
  @override
  OrderCreate rebuild(void Function(OrderCreateBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  OrderCreateBuilder toBuilder() => OrderCreateBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is OrderCreate &&
        currency == other.currency &&
        displayedTotalMinor == other.displayedTotalMinor &&
        playCardId == other.playCardId &&
        addressId == other.addressId &&
        lines == other.lines;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, currency.hashCode);
    _$hash = $jc(_$hash, displayedTotalMinor.hashCode);
    _$hash = $jc(_$hash, playCardId.hashCode);
    _$hash = $jc(_$hash, addressId.hashCode);
    _$hash = $jc(_$hash, lines.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'OrderCreate')
          ..add('currency', currency)
          ..add('displayedTotalMinor', displayedTotalMinor)
          ..add('playCardId', playCardId)
          ..add('addressId', addressId)
          ..add('lines', lines))
        .toString();
  }
}

class OrderCreateBuilder implements Builder<OrderCreate, OrderCreateBuilder> {
  _$OrderCreate? _$v;

  Currency? _currency;
  Currency? get currency => _$this._currency;
  set currency(Currency? currency) => _$this._currency = currency;

  int? _displayedTotalMinor;
  int? get displayedTotalMinor => _$this._displayedTotalMinor;
  set displayedTotalMinor(int? displayedTotalMinor) =>
      _$this._displayedTotalMinor = displayedTotalMinor;

  PlayCardId? _playCardId;
  PlayCardId? get playCardId => _$this._playCardId;
  set playCardId(PlayCardId? playCardId) => _$this._playCardId = playCardId;

  String? _addressId;
  String? get addressId => _$this._addressId;
  set addressId(String? addressId) => _$this._addressId = addressId;

  ListBuilder<OrderLineRequest>? _lines;
  ListBuilder<OrderLineRequest> get lines =>
      _$this._lines ??= ListBuilder<OrderLineRequest>();
  set lines(ListBuilder<OrderLineRequest>? lines) => _$this._lines = lines;

  OrderCreateBuilder() {
    OrderCreate._defaults(this);
  }

  OrderCreateBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _currency = $v.currency;
      _displayedTotalMinor = $v.displayedTotalMinor;
      _playCardId = $v.playCardId;
      _addressId = $v.addressId;
      _lines = $v.lines.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(OrderCreate other) {
    _$v = other as _$OrderCreate;
  }

  @override
  void update(void Function(OrderCreateBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  OrderCreate build() => _build();

  _$OrderCreate _build() {
    _$OrderCreate _$result;
    try {
      _$result = _$v ??
          _$OrderCreate._(
            currency: BuiltValueNullFieldError.checkNotNull(
                currency, r'OrderCreate', 'currency'),
            displayedTotalMinor: BuiltValueNullFieldError.checkNotNull(
                displayedTotalMinor, r'OrderCreate', 'displayedTotalMinor'),
            playCardId: BuiltValueNullFieldError.checkNotNull(
                playCardId, r'OrderCreate', 'playCardId'),
            addressId: BuiltValueNullFieldError.checkNotNull(
                addressId, r'OrderCreate', 'addressId'),
            lines: lines.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'lines';
        lines.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'OrderCreate', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
