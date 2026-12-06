// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'auth_providers.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$AuthProviders extends AuthProviders {
  @override
  final bool google;
  @override
  final bool facebook;
  @override
  final bool apple;

  factory _$AuthProviders([void Function(AuthProvidersBuilder)? updates]) =>
      (AuthProvidersBuilder()..update(updates))._build();

  _$AuthProviders._(
      {required this.google, required this.facebook, required this.apple})
      : super._();
  @override
  AuthProviders rebuild(void Function(AuthProvidersBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  AuthProvidersBuilder toBuilder() => AuthProvidersBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is AuthProviders &&
        google == other.google &&
        facebook == other.facebook &&
        apple == other.apple;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, google.hashCode);
    _$hash = $jc(_$hash, facebook.hashCode);
    _$hash = $jc(_$hash, apple.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'AuthProviders')
          ..add('google', google)
          ..add('facebook', facebook)
          ..add('apple', apple))
        .toString();
  }
}

class AuthProvidersBuilder
    implements Builder<AuthProviders, AuthProvidersBuilder> {
  _$AuthProviders? _$v;

  bool? _google;
  bool? get google => _$this._google;
  set google(bool? google) => _$this._google = google;

  bool? _facebook;
  bool? get facebook => _$this._facebook;
  set facebook(bool? facebook) => _$this._facebook = facebook;

  bool? _apple;
  bool? get apple => _$this._apple;
  set apple(bool? apple) => _$this._apple = apple;

  AuthProvidersBuilder() {
    AuthProviders._defaults(this);
  }

  AuthProvidersBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _google = $v.google;
      _facebook = $v.facebook;
      _apple = $v.apple;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(AuthProviders other) {
    _$v = other as _$AuthProviders;
  }

  @override
  void update(void Function(AuthProvidersBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  AuthProviders build() => _build();

  _$AuthProviders _build() {
    final _$result = _$v ??
        _$AuthProviders._(
          google: BuiltValueNullFieldError.checkNotNull(
              google, r'AuthProviders', 'google'),
          facebook: BuiltValueNullFieldError.checkNotNull(
              facebook, r'AuthProviders', 'facebook'),
          apple: BuiltValueNullFieldError.checkNotNull(
              apple, r'AuthProviders', 'apple'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
