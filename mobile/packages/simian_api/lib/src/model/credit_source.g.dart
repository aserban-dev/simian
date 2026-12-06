// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'credit_source.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$CreditSource extends CreditSource {
  @override
  final String source_;
  @override
  final String license;

  factory _$CreditSource([void Function(CreditSourceBuilder)? updates]) =>
      (CreditSourceBuilder()..update(updates))._build();

  _$CreditSource._({required this.source_, required this.license}) : super._();
  @override
  CreditSource rebuild(void Function(CreditSourceBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  CreditSourceBuilder toBuilder() => CreditSourceBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is CreditSource &&
        source_ == other.source_ &&
        license == other.license;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, source_.hashCode);
    _$hash = $jc(_$hash, license.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'CreditSource')
          ..add('source_', source_)
          ..add('license', license))
        .toString();
  }
}

class CreditSourceBuilder
    implements Builder<CreditSource, CreditSourceBuilder> {
  _$CreditSource? _$v;

  String? _source_;
  String? get source_ => _$this._source_;
  set source_(String? source_) => _$this._source_ = source_;

  String? _license;
  String? get license => _$this._license;
  set license(String? license) => _$this._license = license;

  CreditSourceBuilder() {
    CreditSource._defaults(this);
  }

  CreditSourceBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _source_ = $v.source_;
      _license = $v.license;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(CreditSource other) {
    _$v = other as _$CreditSource;
  }

  @override
  void update(void Function(CreditSourceBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  CreditSource build() => _build();

  _$CreditSource _build() {
    final _$result = _$v ??
        _$CreditSource._(
          source_: BuiltValueNullFieldError.checkNotNull(
              source_, r'CreditSource', 'source_'),
          license: BuiltValueNullFieldError.checkNotNull(
              license, r'CreditSource', 'license'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
