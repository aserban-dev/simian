// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'device_token.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$DeviceToken extends DeviceToken {
  @override
  final String token;

  factory _$DeviceToken([void Function(DeviceTokenBuilder)? updates]) =>
      (DeviceTokenBuilder()..update(updates))._build();

  _$DeviceToken._({required this.token}) : super._();
  @override
  DeviceToken rebuild(void Function(DeviceTokenBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  DeviceTokenBuilder toBuilder() => DeviceTokenBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is DeviceToken && token == other.token;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, token.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'DeviceToken')..add('token', token))
        .toString();
  }
}

class DeviceTokenBuilder implements Builder<DeviceToken, DeviceTokenBuilder> {
  _$DeviceToken? _$v;

  String? _token;
  String? get token => _$this._token;
  set token(String? token) => _$this._token = token;

  DeviceTokenBuilder() {
    DeviceToken._defaults(this);
  }

  DeviceTokenBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _token = $v.token;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(DeviceToken other) {
    _$v = other as _$DeviceToken;
  }

  @override
  void update(void Function(DeviceTokenBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  DeviceToken build() => _build();

  _$DeviceToken _build() {
    final _$result = _$v ??
        _$DeviceToken._(
          token: BuiltValueNullFieldError.checkNotNull(
              token, r'DeviceToken', 'token'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
