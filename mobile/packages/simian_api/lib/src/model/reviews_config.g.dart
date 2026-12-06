// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'reviews_config.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$ReviewsConfig extends ReviewsConfig {
  @override
  final bool writeEnabled;

  factory _$ReviewsConfig([void Function(ReviewsConfigBuilder)? updates]) =>
      (ReviewsConfigBuilder()..update(updates))._build();

  _$ReviewsConfig._({required this.writeEnabled}) : super._();
  @override
  ReviewsConfig rebuild(void Function(ReviewsConfigBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  ReviewsConfigBuilder toBuilder() => ReviewsConfigBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is ReviewsConfig && writeEnabled == other.writeEnabled;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, writeEnabled.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'ReviewsConfig')
          ..add('writeEnabled', writeEnabled))
        .toString();
  }
}

class ReviewsConfigBuilder
    implements Builder<ReviewsConfig, ReviewsConfigBuilder> {
  _$ReviewsConfig? _$v;

  bool? _writeEnabled;
  bool? get writeEnabled => _$this._writeEnabled;
  set writeEnabled(bool? writeEnabled) => _$this._writeEnabled = writeEnabled;

  ReviewsConfigBuilder() {
    ReviewsConfig._defaults(this);
  }

  ReviewsConfigBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _writeEnabled = $v.writeEnabled;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(ReviewsConfig other) {
    _$v = other as _$ReviewsConfig;
  }

  @override
  void update(void Function(ReviewsConfigBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  ReviewsConfig build() => _build();

  _$ReviewsConfig _build() {
    final _$result = _$v ??
        _$ReviewsConfig._(
          writeEnabled: BuiltValueNullFieldError.checkNotNull(
              writeEnabled, r'ReviewsConfig', 'writeEnabled'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
