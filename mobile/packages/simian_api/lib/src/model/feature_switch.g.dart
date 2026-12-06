// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'feature_switch.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$FeatureSwitch extends FeatureSwitch {
  @override
  final bool enabled;

  factory _$FeatureSwitch([void Function(FeatureSwitchBuilder)? updates]) =>
      (FeatureSwitchBuilder()..update(updates))._build();

  _$FeatureSwitch._({required this.enabled}) : super._();
  @override
  FeatureSwitch rebuild(void Function(FeatureSwitchBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  FeatureSwitchBuilder toBuilder() => FeatureSwitchBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is FeatureSwitch && enabled == other.enabled;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, enabled.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'FeatureSwitch')
          ..add('enabled', enabled))
        .toString();
  }
}

class FeatureSwitchBuilder
    implements Builder<FeatureSwitch, FeatureSwitchBuilder> {
  _$FeatureSwitch? _$v;

  bool? _enabled;
  bool? get enabled => _$this._enabled;
  set enabled(bool? enabled) => _$this._enabled = enabled;

  FeatureSwitchBuilder() {
    FeatureSwitch._defaults(this);
  }

  FeatureSwitchBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _enabled = $v.enabled;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(FeatureSwitch other) {
    _$v = other as _$FeatureSwitch;
  }

  @override
  void update(void Function(FeatureSwitchBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  FeatureSwitch build() => _build();

  _$FeatureSwitch _build() {
    final _$result = _$v ??
        _$FeatureSwitch._(
          enabled: BuiltValueNullFieldError.checkNotNull(
              enabled, r'FeatureSwitch', 'enabled'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
