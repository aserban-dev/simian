// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$Order extends Order {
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
  final int ratePpm;
  @override
  final int totalDisplayMinor;
  @override
  final OrderAddress address;
  @override
  final Warehouse origin;
  @override
  final GeoPoint destination;
  @override
  final BuiltList<OrderLine> lines;

  factory _$Order([void Function(OrderBuilder)? updates]) =>
      (OrderBuilder()..update(updates))._build();

  _$Order._(
      {required this.id,
      required this.number,
      required this.createdAt,
      required this.processingAt,
      required this.shippedAt,
      required this.outForDeliveryAt,
      required this.deliveredAt,
      required this.currency,
      required this.ratePpm,
      required this.totalDisplayMinor,
      required this.address,
      required this.origin,
      required this.destination,
      required this.lines})
      : super._();
  @override
  Order rebuild(void Function(OrderBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  OrderBuilder toBuilder() => OrderBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is Order &&
        id == other.id &&
        number == other.number &&
        createdAt == other.createdAt &&
        processingAt == other.processingAt &&
        shippedAt == other.shippedAt &&
        outForDeliveryAt == other.outForDeliveryAt &&
        deliveredAt == other.deliveredAt &&
        currency == other.currency &&
        ratePpm == other.ratePpm &&
        totalDisplayMinor == other.totalDisplayMinor &&
        address == other.address &&
        origin == other.origin &&
        destination == other.destination &&
        lines == other.lines;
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
    _$hash = $jc(_$hash, ratePpm.hashCode);
    _$hash = $jc(_$hash, totalDisplayMinor.hashCode);
    _$hash = $jc(_$hash, address.hashCode);
    _$hash = $jc(_$hash, origin.hashCode);
    _$hash = $jc(_$hash, destination.hashCode);
    _$hash = $jc(_$hash, lines.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'Order')
          ..add('id', id)
          ..add('number', number)
          ..add('createdAt', createdAt)
          ..add('processingAt', processingAt)
          ..add('shippedAt', shippedAt)
          ..add('outForDeliveryAt', outForDeliveryAt)
          ..add('deliveredAt', deliveredAt)
          ..add('currency', currency)
          ..add('ratePpm', ratePpm)
          ..add('totalDisplayMinor', totalDisplayMinor)
          ..add('address', address)
          ..add('origin', origin)
          ..add('destination', destination)
          ..add('lines', lines))
        .toString();
  }
}

class OrderBuilder implements Builder<Order, OrderBuilder> {
  _$Order? _$v;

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

  int? _ratePpm;
  int? get ratePpm => _$this._ratePpm;
  set ratePpm(int? ratePpm) => _$this._ratePpm = ratePpm;

  int? _totalDisplayMinor;
  int? get totalDisplayMinor => _$this._totalDisplayMinor;
  set totalDisplayMinor(int? totalDisplayMinor) =>
      _$this._totalDisplayMinor = totalDisplayMinor;

  OrderAddressBuilder? _address;
  OrderAddressBuilder get address => _$this._address ??= OrderAddressBuilder();
  set address(OrderAddressBuilder? address) => _$this._address = address;

  WarehouseBuilder? _origin;
  WarehouseBuilder get origin => _$this._origin ??= WarehouseBuilder();
  set origin(WarehouseBuilder? origin) => _$this._origin = origin;

  GeoPointBuilder? _destination;
  GeoPointBuilder get destination => _$this._destination ??= GeoPointBuilder();
  set destination(GeoPointBuilder? destination) =>
      _$this._destination = destination;

  ListBuilder<OrderLine>? _lines;
  ListBuilder<OrderLine> get lines =>
      _$this._lines ??= ListBuilder<OrderLine>();
  set lines(ListBuilder<OrderLine>? lines) => _$this._lines = lines;

  OrderBuilder() {
    Order._defaults(this);
  }

  OrderBuilder get _$this {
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
      _ratePpm = $v.ratePpm;
      _totalDisplayMinor = $v.totalDisplayMinor;
      _address = $v.address.toBuilder();
      _origin = $v.origin.toBuilder();
      _destination = $v.destination.toBuilder();
      _lines = $v.lines.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(Order other) {
    _$v = other as _$Order;
  }

  @override
  void update(void Function(OrderBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  Order build() => _build();

  _$Order _build() {
    _$Order _$result;
    try {
      _$result = _$v ??
          _$Order._(
            id: BuiltValueNullFieldError.checkNotNull(id, r'Order', 'id'),
            number: BuiltValueNullFieldError.checkNotNull(
                number, r'Order', 'number'),
            createdAt: BuiltValueNullFieldError.checkNotNull(
                createdAt, r'Order', 'createdAt'),
            processingAt: BuiltValueNullFieldError.checkNotNull(
                processingAt, r'Order', 'processingAt'),
            shippedAt: BuiltValueNullFieldError.checkNotNull(
                shippedAt, r'Order', 'shippedAt'),
            outForDeliveryAt: BuiltValueNullFieldError.checkNotNull(
                outForDeliveryAt, r'Order', 'outForDeliveryAt'),
            deliveredAt: BuiltValueNullFieldError.checkNotNull(
                deliveredAt, r'Order', 'deliveredAt'),
            currency: BuiltValueNullFieldError.checkNotNull(
                currency, r'Order', 'currency'),
            ratePpm: BuiltValueNullFieldError.checkNotNull(
                ratePpm, r'Order', 'ratePpm'),
            totalDisplayMinor: BuiltValueNullFieldError.checkNotNull(
                totalDisplayMinor, r'Order', 'totalDisplayMinor'),
            address: address.build(),
            origin: origin.build(),
            destination: destination.build(),
            lines: lines.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'address';
        address.build();
        _$failedField = 'origin';
        origin.build();
        _$failedField = 'destination';
        destination.build();
        _$failedField = 'lines';
        lines.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(r'Order', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
