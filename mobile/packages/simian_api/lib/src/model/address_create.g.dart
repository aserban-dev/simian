// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'address_create.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$AddressCreate extends AddressCreate {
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
  @override
  final bool? isDefault;

  factory _$AddressCreate([void Function(AddressCreateBuilder)? updates]) =>
      (AddressCreateBuilder()..update(updates))._build();

  _$AddressCreate._(
      {required this.name,
      required this.street,
      required this.city,
      required this.postcode,
      required this.country,
      this.isDefault})
      : super._();
  @override
  AddressCreate rebuild(void Function(AddressCreateBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  AddressCreateBuilder toBuilder() => AddressCreateBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is AddressCreate &&
        name == other.name &&
        street == other.street &&
        city == other.city &&
        postcode == other.postcode &&
        country == other.country &&
        isDefault == other.isDefault;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, name.hashCode);
    _$hash = $jc(_$hash, street.hashCode);
    _$hash = $jc(_$hash, city.hashCode);
    _$hash = $jc(_$hash, postcode.hashCode);
    _$hash = $jc(_$hash, country.hashCode);
    _$hash = $jc(_$hash, isDefault.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'AddressCreate')
          ..add('name', name)
          ..add('street', street)
          ..add('city', city)
          ..add('postcode', postcode)
          ..add('country', country)
          ..add('isDefault', isDefault))
        .toString();
  }
}

class AddressCreateBuilder
    implements Builder<AddressCreate, AddressCreateBuilder> {
  _$AddressCreate? _$v;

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

  bool? _isDefault;
  bool? get isDefault => _$this._isDefault;
  set isDefault(bool? isDefault) => _$this._isDefault = isDefault;

  AddressCreateBuilder() {
    AddressCreate._defaults(this);
  }

  AddressCreateBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _name = $v.name;
      _street = $v.street;
      _city = $v.city;
      _postcode = $v.postcode;
      _country = $v.country;
      _isDefault = $v.isDefault;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(AddressCreate other) {
    _$v = other as _$AddressCreate;
  }

  @override
  void update(void Function(AddressCreateBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  AddressCreate build() => _build();

  _$AddressCreate _build() {
    final _$result = _$v ??
        _$AddressCreate._(
          name: BuiltValueNullFieldError.checkNotNull(
              name, r'AddressCreate', 'name'),
          street: BuiltValueNullFieldError.checkNotNull(
              street, r'AddressCreate', 'street'),
          city: BuiltValueNullFieldError.checkNotNull(
              city, r'AddressCreate', 'city'),
          postcode: BuiltValueNullFieldError.checkNotNull(
              postcode, r'AddressCreate', 'postcode'),
          country: BuiltValueNullFieldError.checkNotNull(
              country, r'AddressCreate', 'country'),
          isDefault: isDefault,
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
