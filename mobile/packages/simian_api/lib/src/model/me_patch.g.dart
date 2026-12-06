// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'me_patch.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$MePatch extends MePatch {
  @override
  final Language? language;
  @override
  final Currency? currency;
  @override
  final bool? notificationsEnabled;

  factory _$MePatch([void Function(MePatchBuilder)? updates]) =>
      (MePatchBuilder()..update(updates))._build();

  _$MePatch._({this.language, this.currency, this.notificationsEnabled})
      : super._();
  @override
  MePatch rebuild(void Function(MePatchBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  MePatchBuilder toBuilder() => MePatchBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is MePatch &&
        language == other.language &&
        currency == other.currency &&
        notificationsEnabled == other.notificationsEnabled;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, language.hashCode);
    _$hash = $jc(_$hash, currency.hashCode);
    _$hash = $jc(_$hash, notificationsEnabled.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'MePatch')
          ..add('language', language)
          ..add('currency', currency)
          ..add('notificationsEnabled', notificationsEnabled))
        .toString();
  }
}

class MePatchBuilder implements Builder<MePatch, MePatchBuilder> {
  _$MePatch? _$v;

  Language? _language;
  Language? get language => _$this._language;
  set language(Language? language) => _$this._language = language;

  Currency? _currency;
  Currency? get currency => _$this._currency;
  set currency(Currency? currency) => _$this._currency = currency;

  bool? _notificationsEnabled;
  bool? get notificationsEnabled => _$this._notificationsEnabled;
  set notificationsEnabled(bool? notificationsEnabled) =>
      _$this._notificationsEnabled = notificationsEnabled;

  MePatchBuilder() {
    MePatch._defaults(this);
  }

  MePatchBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _language = $v.language;
      _currency = $v.currency;
      _notificationsEnabled = $v.notificationsEnabled;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(MePatch other) {
    _$v = other as _$MePatch;
  }

  @override
  void update(void Function(MePatchBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  MePatch build() => _build();

  _$MePatch _build() {
    final _$result = _$v ??
        _$MePatch._(
          language: language,
          currency: currency,
          notificationsEnabled: notificationsEnabled,
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
