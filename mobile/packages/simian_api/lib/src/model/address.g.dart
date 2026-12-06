// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'address.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$Address extends Address {
  @override
  final String id;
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
  final bool isDefault;
  @override
  final GeoPoint location;

  factory _$Address([void Function(AddressBuilder)? updates]) =>
      (AddressBuilder()..update(updates))._build();

  _$Address._(
      {required this.id,
      required this.name,
      required this.street,
      required this.city,
      required this.postcode,
      required this.country,
      required this.isDefault,
      required this.location})
      : super._();
  @override
  Address rebuild(void Function(AddressBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  AddressBuilder toBuilder() => AddressBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is Address &&
        id == other.id &&
        name == other.name &&
        street == other.street &&
        city == other.city &&
        postcode == other.postcode &&
        country == other.country &&
        isDefault == other.isDefault &&
        location == other.location;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, id.hashCode);
    _$hash = $jc(_$hash, name.hashCode);
    _$hash = $jc(_$hash, street.hashCode);
    _$hash = $jc(_$hash, city.hashCode);
    _$hash = $jc(_$hash, postcode.hashCode);
    _$hash = $jc(_$hash, country.hashCode);
    _$hash = $jc(_$hash, isDefault.hashCode);
    _$hash = $jc(_$hash, location.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'Address')
          ..add('id', id)
          ..add('name', name)
          ..add('street', street)
          ..add('city', city)
          ..add('postcode', postcode)
          ..add('country', country)
          ..add('isDefault', isDefault)
          ..add('location', location))
        .toString();
  }
}

class AddressBuilder implements Builder<Address, AddressBuilder> {
  _$Address? _$v;

  String? _id;
  String? get id => _$this._id;
  set id(String? id) => _$this._id = id;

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

  GeoPointBuilder? _location;
  GeoPointBuilder get location => _$this._location ??= GeoPointBuilder();
  set location(GeoPointBuilder? location) => _$this._location = location;

  AddressBuilder() {
    Address._defaults(this);
  }

  AddressBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _id = $v.id;
      _name = $v.name;
      _street = $v.street;
      _city = $v.city;
      _postcode = $v.postcode;
      _country = $v.country;
      _isDefault = $v.isDefault;
      _location = $v.location.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(Address other) {
    _$v = other as _$Address;
  }

  @override
  void update(void Function(AddressBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  Address build() => _build();

  _$Address _build() {
    _$Address _$result;
    try {
      _$result = _$v ??
          _$Address._(
            id: BuiltValueNullFieldError.checkNotNull(id, r'Address', 'id'),
            name:
                BuiltValueNullFieldError.checkNotNull(name, r'Address', 'name'),
            street: BuiltValueNullFieldError.checkNotNull(
                street, r'Address', 'street'),
            city:
                BuiltValueNullFieldError.checkNotNull(city, r'Address', 'city'),
            postcode: BuiltValueNullFieldError.checkNotNull(
                postcode, r'Address', 'postcode'),
            country: BuiltValueNullFieldError.checkNotNull(
                country, r'Address', 'country'),
            isDefault: BuiltValueNullFieldError.checkNotNull(
                isDefault, r'Address', 'isDefault'),
            location: location.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'location';
        location.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'Address', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
