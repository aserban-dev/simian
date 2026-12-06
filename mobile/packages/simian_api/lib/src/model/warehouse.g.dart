// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'warehouse.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$Warehouse extends Warehouse {
  @override
  final String name;
  @override
  final GeoPoint location;

  factory _$Warehouse([void Function(WarehouseBuilder)? updates]) =>
      (WarehouseBuilder()..update(updates))._build();

  _$Warehouse._({required this.name, required this.location}) : super._();
  @override
  Warehouse rebuild(void Function(WarehouseBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  WarehouseBuilder toBuilder() => WarehouseBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is Warehouse &&
        name == other.name &&
        location == other.location;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, name.hashCode);
    _$hash = $jc(_$hash, location.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'Warehouse')
          ..add('name', name)
          ..add('location', location))
        .toString();
  }
}

class WarehouseBuilder implements Builder<Warehouse, WarehouseBuilder> {
  _$Warehouse? _$v;

  String? _name;
  String? get name => _$this._name;
  set name(String? name) => _$this._name = name;

  GeoPointBuilder? _location;
  GeoPointBuilder get location => _$this._location ??= GeoPointBuilder();
  set location(GeoPointBuilder? location) => _$this._location = location;

  WarehouseBuilder() {
    Warehouse._defaults(this);
  }

  WarehouseBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _name = $v.name;
      _location = $v.location.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(Warehouse other) {
    _$v = other as _$Warehouse;
  }

  @override
  void update(void Function(WarehouseBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  Warehouse build() => _build();

  _$Warehouse _build() {
    _$Warehouse _$result;
    try {
      _$result = _$v ??
          _$Warehouse._(
            name: BuiltValueNullFieldError.checkNotNull(
                name, r'Warehouse', 'name'),
            location: location.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'location';
        location.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'Warehouse', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
