// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'order_address.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$OrderAddress extends OrderAddress {
  @override
  final String name;
  @override
  final String street;
  @override
  final String city;
  @override
  final String postcode;
  @override
  final String country;

  factory _$OrderAddress([void Function(OrderAddressBuilder)? updates]) =>
      (OrderAddressBuilder()..update(updates))._build();

  _$OrderAddress._(
      {required this.name,
      required this.street,
      required this.city,
      required this.postcode,
      required this.country})
      : super._();
  @override
  OrderAddress rebuild(void Function(OrderAddressBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  OrderAddressBuilder toBuilder() => OrderAddressBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is OrderAddress &&
        name == other.name &&
        street == other.street &&
        city == other.city &&
        postcode == other.postcode &&
        country == other.country;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, name.hashCode);
    _$hash = $jc(_$hash, street.hashCode);
    _$hash = $jc(_$hash, city.hashCode);
    _$hash = $jc(_$hash, postcode.hashCode);
    _$hash = $jc(_$hash, country.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'OrderAddress')
          ..add('name', name)
          ..add('street', street)
          ..add('city', city)
          ..add('postcode', postcode)
          ..add('country', country))
        .toString();
  }
}

class OrderAddressBuilder
    implements Builder<OrderAddress, OrderAddressBuilder> {
  _$OrderAddress? _$v;

  String? _name;
  String? get name => _$this._name;
  set name(String? name) => _$this._name = name;

  String? _street;
  String? get street => _$this._street;
  set street(String? street) => _$this._street = street;

  String? _city;
  String? get city => _$this._city;
  set city(String? city) => _$this._city = city;

  String? _postcode;
  String? get postcode => _$this._postcode;
  set postcode(String? postcode) => _$this._postcode = postcode;

  String? _country;
  String? get country => _$this._country;
  set country(String? country) => _$this._country = country;

  OrderAddressBuilder() {
    OrderAddress._defaults(this);
  }

  OrderAddressBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _name = $v.name;
      _street = $v.street;
      _city = $v.city;
      _postcode = $v.postcode;
      _country = $v.country;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(OrderAddress other) {
    _$v = other as _$OrderAddress;
  }

  @override
  void update(void Function(OrderAddressBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  OrderAddress build() => _build();

  _$OrderAddress _build() {
    final _$result = _$v ??
        _$OrderAddress._(
          name: BuiltValueNullFieldError.checkNotNull(
              name, r'OrderAddress', 'name'),
          street: BuiltValueNullFieldError.checkNotNull(
              street, r'OrderAddress', 'street'),
          city: BuiltValueNullFieldError.checkNotNull(
              city, r'OrderAddress', 'city'),
          postcode: BuiltValueNullFieldError.checkNotNull(
              postcode, r'OrderAddress', 'postcode'),
          country: BuiltValueNullFieldError.checkNotNull(
              country, r'OrderAddress', 'country'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
