// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'credit_item.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$CreditItem extends CreditItem {
  @override
  final String source_;
  @override
  final String license;
  @override
  final String? creatorName;
  @override
  final String sourceUrl;

  factory _$CreditItem([void Function(CreditItemBuilder)? updates]) =>
      (CreditItemBuilder()..update(updates))._build();

  _$CreditItem._(
      {required this.source_,
      required this.license,
      this.creatorName,
      required this.sourceUrl})
      : super._();
  @override
  CreditItem rebuild(void Function(CreditItemBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  CreditItemBuilder toBuilder() => CreditItemBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is CreditItem &&
        source_ == other.source_ &&
        license == other.license &&
        creatorName == other.creatorName &&
        sourceUrl == other.sourceUrl;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, source_.hashCode);
    _$hash = $jc(_$hash, license.hashCode);
    _$hash = $jc(_$hash, creatorName.hashCode);
    _$hash = $jc(_$hash, sourceUrl.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'CreditItem')
          ..add('source_', source_)
          ..add('license', license)
          ..add('creatorName', creatorName)
          ..add('sourceUrl', sourceUrl))
        .toString();
  }
}

class CreditItemBuilder implements Builder<CreditItem, CreditItemBuilder> {
  _$CreditItem? _$v;

  String? _source_;
  String? get source_ => _$this._source_;
  set source_(String? source_) => _$this._source_ = source_;

  String? _license;
  String? get license => _$this._license;
  set license(String? license) => _$this._license = license;

  String? _creatorName;
  String? get creatorName => _$this._creatorName;
  set creatorName(String? creatorName) => _$this._creatorName = creatorName;

  String? _sourceUrl;
  String? get sourceUrl => _$this._sourceUrl;
  set sourceUrl(String? sourceUrl) => _$this._sourceUrl = sourceUrl;

  CreditItemBuilder() {
    CreditItem._defaults(this);
  }

  CreditItemBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _source_ = $v.source_;
      _license = $v.license;
      _creatorName = $v.creatorName;
      _sourceUrl = $v.sourceUrl;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(CreditItem other) {
    _$v = other as _$CreditItem;
  }

  @override
  void update(void Function(CreditItemBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  CreditItem build() => _build();

  _$CreditItem _build() {
    final _$result = _$v ??
        _$CreditItem._(
          source_: BuiltValueNullFieldError.checkNotNull(
              source_, r'CreditItem', 'source_'),
          license: BuiltValueNullFieldError.checkNotNull(
              license, r'CreditItem', 'license'),
          creatorName: creatorName,
          sourceUrl: BuiltValueNullFieldError.checkNotNull(
              sourceUrl, r'CreditItem', 'sourceUrl'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
