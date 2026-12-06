// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'credit_page.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$CreditPage extends CreditPage {
  @override
  final BuiltList<CreditSource> sources;
  @override
  final BuiltList<CreditItem> items;
  @override
  final String? nextCursor;

  factory _$CreditPage([void Function(CreditPageBuilder)? updates]) =>
      (CreditPageBuilder()..update(updates))._build();

  _$CreditPage._({required this.sources, required this.items, this.nextCursor})
      : super._();
  @override
  CreditPage rebuild(void Function(CreditPageBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  CreditPageBuilder toBuilder() => CreditPageBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is CreditPage &&
        sources == other.sources &&
        items == other.items &&
        nextCursor == other.nextCursor;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, sources.hashCode);
    _$hash = $jc(_$hash, items.hashCode);
    _$hash = $jc(_$hash, nextCursor.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'CreditPage')
          ..add('sources', sources)
          ..add('items', items)
          ..add('nextCursor', nextCursor))
        .toString();
  }
}

class CreditPageBuilder implements Builder<CreditPage, CreditPageBuilder> {
  _$CreditPage? _$v;

  ListBuilder<CreditSource>? _sources;
  ListBuilder<CreditSource> get sources =>
      _$this._sources ??= ListBuilder<CreditSource>();
  set sources(ListBuilder<CreditSource>? sources) => _$this._sources = sources;

  ListBuilder<CreditItem>? _items;
  ListBuilder<CreditItem> get items =>
      _$this._items ??= ListBuilder<CreditItem>();
  set items(ListBuilder<CreditItem>? items) => _$this._items = items;

  String? _nextCursor;
  String? get nextCursor => _$this._nextCursor;
  set nextCursor(String? nextCursor) => _$this._nextCursor = nextCursor;

  CreditPageBuilder() {
    CreditPage._defaults(this);
  }

  CreditPageBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _sources = $v.sources.toBuilder();
      _items = $v.items.toBuilder();
      _nextCursor = $v.nextCursor;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(CreditPage other) {
    _$v = other as _$CreditPage;
  }

  @override
  void update(void Function(CreditPageBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  CreditPage build() => _build();

  _$CreditPage _build() {
    _$CreditPage _$result;
    try {
      _$result = _$v ??
          _$CreditPage._(
            sources: sources.build(),
            items: items.build(),
            nextCursor: nextCursor,
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'sources';
        sources.build();
        _$failedField = 'items';
        items.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'CreditPage', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
