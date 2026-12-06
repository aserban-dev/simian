// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'auth_config.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$AuthConfig extends AuthConfig {
  @override
  final bool enabled;
  @override
  final AuthProviders providers;

  factory _$AuthConfig([void Function(AuthConfigBuilder)? updates]) =>
      (AuthConfigBuilder()..update(updates))._build();

  _$AuthConfig._({required this.enabled, required this.providers}) : super._();
  @override
  AuthConfig rebuild(void Function(AuthConfigBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  AuthConfigBuilder toBuilder() => AuthConfigBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is AuthConfig &&
        enabled == other.enabled &&
        providers == other.providers;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, enabled.hashCode);
    _$hash = $jc(_$hash, providers.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'AuthConfig')
          ..add('enabled', enabled)
          ..add('providers', providers))
        .toString();
  }
}

class AuthConfigBuilder implements Builder<AuthConfig, AuthConfigBuilder> {
  _$AuthConfig? _$v;

  bool? _enabled;
  bool? get enabled => _$this._enabled;
  set enabled(bool? enabled) => _$this._enabled = enabled;

  AuthProvidersBuilder? _providers;
  AuthProvidersBuilder get providers =>
      _$this._providers ??= AuthProvidersBuilder();
  set providers(AuthProvidersBuilder? providers) =>
      _$this._providers = providers;

  AuthConfigBuilder() {
    AuthConfig._defaults(this);
  }

  AuthConfigBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _enabled = $v.enabled;
      _providers = $v.providers.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(AuthConfig other) {
    _$v = other as _$AuthConfig;
  }

  @override
  void update(void Function(AuthConfigBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  AuthConfig build() => _build();

  _$AuthConfig _build() {
    _$AuthConfig _$result;
    try {
      _$result = _$v ??
          _$AuthConfig._(
            enabled: BuiltValueNullFieldError.checkNotNull(
                enabled, r'AuthConfig', 'enabled'),
            providers: providers.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'providers';
        providers.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'AuthConfig', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
