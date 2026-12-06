// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'client_config.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$ClientConfig extends ClientConfig {
  @override
  final AuthConfig auth;
  @override
  final FeatureSwitch maps;
  @override
  final FeatureSwitch push;
  @override
  final FeatureSwitch tips;
  @override
  final ReviewsConfig reviews;
  @override
  final FeatureSwitch images;
  @override
  final FeatureSwitch integrity;
  @override
  final RateLimits ratelimit;

  factory _$ClientConfig([void Function(ClientConfigBuilder)? updates]) =>
      (ClientConfigBuilder()..update(updates))._build();

  _$ClientConfig._(
      {required this.auth,
      required this.maps,
      required this.push,
      required this.tips,
      required this.reviews,
      required this.images,
      required this.integrity,
      required this.ratelimit})
      : super._();
  @override
  ClientConfig rebuild(void Function(ClientConfigBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  ClientConfigBuilder toBuilder() => ClientConfigBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is ClientConfig &&
        auth == other.auth &&
        maps == other.maps &&
        push == other.push &&
        tips == other.tips &&
        reviews == other.reviews &&
        images == other.images &&
        integrity == other.integrity &&
        ratelimit == other.ratelimit;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, auth.hashCode);
    _$hash = $jc(_$hash, maps.hashCode);
    _$hash = $jc(_$hash, push.hashCode);
    _$hash = $jc(_$hash, tips.hashCode);
    _$hash = $jc(_$hash, reviews.hashCode);
    _$hash = $jc(_$hash, images.hashCode);
    _$hash = $jc(_$hash, integrity.hashCode);
    _$hash = $jc(_$hash, ratelimit.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'ClientConfig')
          ..add('auth', auth)
          ..add('maps', maps)
          ..add('push', push)
          ..add('tips', tips)
          ..add('reviews', reviews)
          ..add('images', images)
          ..add('integrity', integrity)
          ..add('ratelimit', ratelimit))
        .toString();
  }
}

class ClientConfigBuilder
    implements Builder<ClientConfig, ClientConfigBuilder> {
  _$ClientConfig? _$v;

  AuthConfigBuilder? _auth;
  AuthConfigBuilder get auth => _$this._auth ??= AuthConfigBuilder();
  set auth(AuthConfigBuilder? auth) => _$this._auth = auth;

  FeatureSwitchBuilder? _maps;
  FeatureSwitchBuilder get maps => _$this._maps ??= FeatureSwitchBuilder();
  set maps(FeatureSwitchBuilder? maps) => _$this._maps = maps;

  FeatureSwitchBuilder? _push;
  FeatureSwitchBuilder get push => _$this._push ??= FeatureSwitchBuilder();
  set push(FeatureSwitchBuilder? push) => _$this._push = push;

  FeatureSwitchBuilder? _tips;
  FeatureSwitchBuilder get tips => _$this._tips ??= FeatureSwitchBuilder();
  set tips(FeatureSwitchBuilder? tips) => _$this._tips = tips;

  ReviewsConfigBuilder? _reviews;
  ReviewsConfigBuilder get reviews =>
      _$this._reviews ??= ReviewsConfigBuilder();
  set reviews(ReviewsConfigBuilder? reviews) => _$this._reviews = reviews;

  FeatureSwitchBuilder? _images;
  FeatureSwitchBuilder get images => _$this._images ??= FeatureSwitchBuilder();
  set images(FeatureSwitchBuilder? images) => _$this._images = images;

  FeatureSwitchBuilder? _integrity;
  FeatureSwitchBuilder get integrity =>
      _$this._integrity ??= FeatureSwitchBuilder();
  set integrity(FeatureSwitchBuilder? integrity) =>
      _$this._integrity = integrity;

  RateLimitsBuilder? _ratelimit;
  RateLimitsBuilder get ratelimit => _$this._ratelimit ??= RateLimitsBuilder();
  set ratelimit(RateLimitsBuilder? ratelimit) => _$this._ratelimit = ratelimit;

  ClientConfigBuilder() {
    ClientConfig._defaults(this);
  }

  ClientConfigBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _auth = $v.auth.toBuilder();
      _maps = $v.maps.toBuilder();
      _push = $v.push.toBuilder();
      _tips = $v.tips.toBuilder();
      _reviews = $v.reviews.toBuilder();
      _images = $v.images.toBuilder();
      _integrity = $v.integrity.toBuilder();
      _ratelimit = $v.ratelimit.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(ClientConfig other) {
    _$v = other as _$ClientConfig;
  }

  @override
  void update(void Function(ClientConfigBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  ClientConfig build() => _build();

  _$ClientConfig _build() {
    _$ClientConfig _$result;
    try {
      _$result = _$v ??
          _$ClientConfig._(
            auth: auth.build(),
            maps: maps.build(),
            push: push.build(),
            tips: tips.build(),
            reviews: reviews.build(),
            images: images.build(),
            integrity: integrity.build(),
            ratelimit: ratelimit.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'auth';
        auth.build();
        _$failedField = 'maps';
        maps.build();
        _$failedField = 'push';
        push.build();
        _$failedField = 'tips';
        tips.build();
        _$failedField = 'reviews';
        reviews.build();
        _$failedField = 'images';
        images.build();
        _$failedField = 'integrity';
        integrity.build();
        _$failedField = 'ratelimit';
        ratelimit.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'ClientConfig', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
