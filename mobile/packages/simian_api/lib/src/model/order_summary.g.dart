// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_summary.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$OrderSummary extends OrderSummary {
  @override
  final String id;
  @override
  final String number;
  @override
  final DateTime createdAt;
  @override
  final DateTime processingAt;
  @override
  final DateTime shippedAt;
  @override
  final DateTime outForDeliveryAt;
  @override
  final DateTime deliveredAt;
  @override
  final Currency currency;
  @override
  final int totalDisplayMinor;

  factory _$OrderSummary([void Function(OrderSummaryBuilder)? updates]) =>
      (OrderSummaryBuilder()..update(updates))._build();

  _$OrderSummary._(
      {required this.id,
      required this.number,
      required this.createdAt,
      required this.processingAt,
      required this.shippedAt,
      required this.outForDeliveryAt,
      required this.deliveredAt,
      required this.currency,
      required this.totalDisplayMinor})
      : super._();
  @override
  OrderSummary rebuild(void Function(OrderSummaryBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  OrderSummaryBuilder toBuilder() => OrderSummaryBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is OrderSummary &&
        id == other.id &&
        number == other.number &&
        createdAt == other.createdAt &&
        processingAt == other.processingAt &&
        shippedAt == other.shippedAt &&
        outForDeliveryAt == other.outForDeliveryAt &&
        deliveredAt == other.deliveredAt &&
        currency == other.currency &&
        totalDisplayMinor == other.totalDisplayMinor;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, id.hashCode);
    _$hash = $jc(_$hash, number.hashCode);
    _$hash = $jc(_$hash, createdAt.hashCode);
    _$hash = $jc(_$hash, processingAt.hashCode);
    _$hash = $jc(_$hash, shippedAt.hashCode);
    _$hash = $jc(_$hash, outForDeliveryAt.hashCode);
    _$hash = $jc(_$hash, deliveredAt.hashCode);
    _$hash = $jc(_$hash, currency.hashCode);
    _$hash = $jc(_$hash, totalDisplayMinor.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'OrderSummary')
          ..add('id', id)
          ..add('number', number)
          ..add('createdAt', createdAt)
          ..add('processingAt', processingAt)
          ..add('shippedAt', shippedAt)
          ..add('outForDeliveryAt', outForDeliveryAt)
          ..add('deliveredAt', deliveredAt)
          ..add('currency', currency)
          ..add('totalDisplayMinor', totalDisplayMinor))
        .toString();
  }
}

class OrderSummaryBuilder
    implements Builder<OrderSummary, OrderSummaryBuilder> {
  _$OrderSummary? _$v;

  String? _id;
  String? get id => _$this._id;
  set id(String? id) => _$this._id = id;

  String? _number;
  String? get number => _$this._number;
  set number(String? number) => _$this._number = number;

  DateTime? _createdAt;
  DateTime? get createdAt => _$this._createdAt;
  set createdAt(DateTime? createdAt) => _$this._createdAt = createdAt;

  DateTime? _processingAt;
  DateTime? get processingAt => _$this._processingAt;
  set processingAt(DateTime? processingAt) =>
      _$this._processingAt = processingAt;

  DateTime? _shippedAt;
  DateTime? get shippedAt => _$this._shippedAt;
  set shippedAt(DateTime? shippedAt) => _$this._shippedAt = shippedAt;

  DateTime? _outForDeliveryAt;
  DateTime? get outForDeliveryAt => _$this._outForDeliveryAt;
  set outForDeliveryAt(DateTime? outForDeliveryAt) =>
      _$this._outForDeliveryAt = outForDeliveryAt;

  DateTime? _deliveredAt;
  DateTime? get deliveredAt => _$this._deliveredAt;
  set deliveredAt(DateTime? deliveredAt) => _$this._deliveredAt = deliveredAt;

  Currency? _currency;
  Currency? get currency => _$this._currency;
  set currency(Currency? currency) => _$this._currency = currency;

  int? _totalDisplayMinor;
  int? get totalDisplayMinor => _$this._totalDisplayMinor;
  set totalDisplayMinor(int? totalDisplayMinor) =>
      _$this._totalDisplayMinor = totalDisplayMinor;

  OrderSummaryBuilder() {
    OrderSummary._defaults(this);
  }

  OrderSummaryBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _id = $v.id;
      _number = $v.number;
      _createdAt = $v.createdAt;
      _processingAt = $v.processingAt;
      _shippedAt = $v.shippedAt;
      _outForDeliveryAt = $v.outForDeliveryAt;
      _deliveredAt = $v.deliveredAt;
      _currency = $v.currency;
      _totalDisplayMinor = $v.totalDisplayMinor;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(OrderSummary other) {
    _$v = other as _$OrderSummary;
  }

  @override
  void update(void Function(OrderSummaryBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  OrderSummary build() => _build();

  _$OrderSummary _build() {
    final _$result = _$v ??
        _$OrderSummary._(
          id: BuiltValueNullFieldError.checkNotNull(id, r'OrderSummary', 'id'),
          number: BuiltValueNullFieldError.checkNotNull(
              number, r'OrderSummary', 'number'),
          createdAt: BuiltValueNullFieldError.checkNotNull(
              createdAt, r'OrderSummary', 'createdAt'),
          processingAt: BuiltValueNullFieldError.checkNotNull(
              processingAt, r'OrderSummary', 'processingAt'),
          shippedAt: BuiltValueNullFieldError.checkNotNull(
              shippedAt, r'OrderSummary', 'shippedAt'),
          outForDeliveryAt: BuiltValueNullFieldError.checkNotNull(
              outForDeliveryAt, r'OrderSummary', 'outForDeliveryAt'),
          deliveredAt: BuiltValueNullFieldError.checkNotNull(
              deliveredAt, r'OrderSummary', 'deliveredAt'),
          currency: BuiltValueNullFieldError.checkNotNull(
              currency, r'OrderSummary', 'currency'),
          totalDisplayMinor: BuiltValueNullFieldError.checkNotNull(
              totalDisplayMinor, r'OrderSummary', 'totalDisplayMinor'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
