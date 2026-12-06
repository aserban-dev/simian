// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'address_patch.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$AddressPatch extends AddressPatch {
  @override
  final String? name;
  @override
  final String? street;
  @override
  final String? city;
  @override
  final String? postcode;
  @override
  final String? country;
  @override
  final bool? isDefault;

  factory _$AddressPatch([void Function(AddressPatchBuilder)? updates]) =>
      (AddressPatchBuilder()..update(updates))._build();

  _$AddressPatch._(
      {this.name,
      this.street,
      this.city,
      this.postcode,
      this.country,
      this.isDefault})
      : super._();
  @override
  AddressPatch rebuild(void Function(AddressPatchBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  AddressPatchBuilder toBuilder() => AddressPatchBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is AddressPatch &&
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
    return (newBuiltValueToStringHelper(r'AddressPatch')
          ..add('name', name)
          ..add('street', street)
          ..add('city', city)
          ..add('postcode', postcode)
          ..add('country', country)
          ..add('isDefault', isDefault))
        .toString();
  }
}

class AddressPatchBuilder
    implements Builder<AddressPatch, AddressPatchBuilder> {
  _$AddressPatch? _$v;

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

  AddressPatchBuilder() {
    AddressPatch._defaults(this);
  }

  AddressPatchBuilder get _$this {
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
  void replace(AddressPatch other) {
    _$v = other as _$AddressPatch;
  }

  @override
  void update(void Function(AddressPatchBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  AddressPatch build() => _build();

  _$AddressPatch _build() {
    final _$result = _$v ??
        _$AddressPatch._(
          name: name,
          street: street,
          city: city,
          postcode: postcode,
          country: country,
          isDefault: isDefault,
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
