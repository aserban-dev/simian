// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'rate_limits.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$RateLimits extends RateLimits {
  @override
  final int userPerMinute;
  @override
  final int userBurst;
  @override
  final int ordersPerMinute;
  @override
  final int reviewsPerMinute;

  factory _$RateLimits([void Function(RateLimitsBuilder)? updates]) =>
      (RateLimitsBuilder()..update(updates))._build();

  _$RateLimits._(
      {required this.userPerMinute,
      required this.userBurst,
      required this.ordersPerMinute,
      required this.reviewsPerMinute})
      : super._();
  @override
  RateLimits rebuild(void Function(RateLimitsBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  RateLimitsBuilder toBuilder() => RateLimitsBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is RateLimits &&
        userPerMinute == other.userPerMinute &&
        userBurst == other.userBurst &&
        ordersPerMinute == other.ordersPerMinute &&
        reviewsPerMinute == other.reviewsPerMinute;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, userPerMinute.hashCode);
    _$hash = $jc(_$hash, userBurst.hashCode);
    _$hash = $jc(_$hash, ordersPerMinute.hashCode);
    _$hash = $jc(_$hash, reviewsPerMinute.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'RateLimits')
          ..add('userPerMinute', userPerMinute)
          ..add('userBurst', userBurst)
          ..add('ordersPerMinute', ordersPerMinute)
          ..add('reviewsPerMinute', reviewsPerMinute))
        .toString();
  }
}

class RateLimitsBuilder implements Builder<RateLimits, RateLimitsBuilder> {
  _$RateLimits? _$v;

  int? _userPerMinute;
  int? get userPerMinute => _$this._userPerMinute;
  set userPerMinute(int? userPerMinute) =>
      _$this._userPerMinute = userPerMinute;

  int? _userBurst;
  int? get userBurst => _$this._userBurst;
  set userBurst(int? userBurst) => _$this._userBurst = userBurst;

  int? _ordersPerMinute;
  int? get ordersPerMinute => _$this._ordersPerMinute;
  set ordersPerMinute(int? ordersPerMinute) =>
      _$this._ordersPerMinute = ordersPerMinute;

  int? _reviewsPerMinute;
  int? get reviewsPerMinute => _$this._reviewsPerMinute;
  set reviewsPerMinute(int? reviewsPerMinute) =>
      _$this._reviewsPerMinute = reviewsPerMinute;

  RateLimitsBuilder() {
    RateLimits._defaults(this);
  }

  RateLimitsBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _userPerMinute = $v.userPerMinute;
      _userBurst = $v.userBurst;
      _ordersPerMinute = $v.ordersPerMinute;
      _reviewsPerMinute = $v.reviewsPerMinute;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(RateLimits other) {
    _$v = other as _$RateLimits;
  }

  @override
  void update(void Function(RateLimitsBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  RateLimits build() => _build();

  _$RateLimits _build() {
    final _$result = _$v ??
        _$RateLimits._(
          userPerMinute: BuiltValueNullFieldError.checkNotNull(
              userPerMinute, r'RateLimits', 'userPerMinute'),
          userBurst: BuiltValueNullFieldError.checkNotNull(
              userBurst, r'RateLimits', 'userBurst'),
          ordersPerMinute: BuiltValueNullFieldError.checkNotNull(
              ordersPerMinute, r'RateLimits', 'ordersPerMinute'),
          reviewsPerMinute: BuiltValueNullFieldError.checkNotNull(
              reviewsPerMinute, r'RateLimits', 'reviewsPerMinute'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
