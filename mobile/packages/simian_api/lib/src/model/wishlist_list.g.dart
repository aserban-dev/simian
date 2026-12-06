// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'wishlist_list.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$WishlistList extends WishlistList {
  @override
  final BuiltList<ProductSummary> items;

  factory _$WishlistList([void Function(WishlistListBuilder)? updates]) =>
      (WishlistListBuilder()..update(updates))._build();

  _$WishlistList._({required this.items}) : super._();
  @override
  WishlistList rebuild(void Function(WishlistListBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  WishlistListBuilder toBuilder() => WishlistListBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is WishlistList && items == other.items;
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
    return (newBuiltValueToStringHelper(r'WishlistList')..add('items', items))
        .toString();
  }
}

class WishlistListBuilder
    implements Builder<WishlistList, WishlistListBuilder> {
  _$WishlistList? _$v;

  ListBuilder<ProductSummary>? _items;
  ListBuilder<ProductSummary> get items =>
      _$this._items ??= ListBuilder<ProductSummary>();
  set items(ListBuilder<ProductSummary>? items) => _$this._items = items;

  WishlistListBuilder() {
    WishlistList._defaults(this);
  }

  WishlistListBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _items = $v.items.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(WishlistList other) {
    _$v = other as _$WishlistList;
  }

  @override
  void update(void Function(WishlistListBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  WishlistList build() => _build();

  _$WishlistList _build() {
    _$WishlistList _$result;
    try {
      _$result = _$v ??
          _$WishlistList._(
            items: items.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'items';
        items.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'WishlistList', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
