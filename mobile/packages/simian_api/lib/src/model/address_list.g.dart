// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'address_list.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$AddressList extends AddressList {
  @override
  final BuiltList<Address> items;

  factory _$AddressList([void Function(AddressListBuilder)? updates]) =>
      (AddressListBuilder()..update(updates))._build();

  _$AddressList._({required this.items}) : super._();
  @override
  AddressList rebuild(void Function(AddressListBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  AddressListBuilder toBuilder() => AddressListBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is AddressList && items == other.items;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, items.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'AddressList')..add('items', items))
        .toString();
  }
}

class AddressListBuilder implements Builder<AddressList, AddressListBuilder> {
  _$AddressList? _$v;

  ListBuilder<Address>? _items;
  ListBuilder<Address> get items => _$this._items ??= ListBuilder<Address>();
  set items(ListBuilder<Address>? items) => _$this._items = items;

  AddressListBuilder() {
    AddressList._defaults(this);
  }

  AddressListBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _items = $v.items.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(AddressList other) {
    _$v = other as _$AddressList;
  }

  @override
  void update(void Function(AddressListBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  AddressList build() => _build();

  _$AddressList _build() {
    _$AddressList _$result;
    try {
      _$result = _$v ??
          _$AddressList._(
            items: items.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'items';
        items.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'AddressList', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
