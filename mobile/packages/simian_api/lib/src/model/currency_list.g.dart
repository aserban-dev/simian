// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'currency_list.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$CurrencyList extends CurrencyList {
  @override
  final BuiltList<CurrencyRate> items;

  factory _$CurrencyList([void Function(CurrencyListBuilder)? updates]) =>
      (CurrencyListBuilder()..update(updates))._build();

  _$CurrencyList._({required this.items}) : super._();
  @override
  CurrencyList rebuild(void Function(CurrencyListBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  CurrencyListBuilder toBuilder() => CurrencyListBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is CurrencyList && items == other.items;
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
    return (newBuiltValueToStringHelper(r'CurrencyList')..add('items', items))
        .toString();
  }
}

class CurrencyListBuilder
    implements Builder<CurrencyList, CurrencyListBuilder> {
  _$CurrencyList? _$v;

  ListBuilder<CurrencyRate>? _items;
  ListBuilder<CurrencyRate> get items =>
      _$this._items ??= ListBuilder<CurrencyRate>();
  set items(ListBuilder<CurrencyRate>? items) => _$this._items = items;

  CurrencyListBuilder() {
    CurrencyList._defaults(this);
  }

  CurrencyListBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _items = $v.items.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(CurrencyList other) {
    _$v = other as _$CurrencyList;
  }

  @override
  void update(void Function(CurrencyListBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  CurrencyList build() => _build();

  _$CurrencyList _build() {
    _$CurrencyList _$result;
    try {
      _$result = _$v ??
          _$CurrencyList._(
            items: items.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'items';
        items.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'CurrencyList', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
