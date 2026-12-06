// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'me.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$Me extends Me {
  @override
  final String? displayName;
  @override
  final String? email;
  @override
  final String? avatarUrl;
  @override
  final Language language;
  @override
  final Currency currency;
  @override
  final bool notificationsEnabled;

  factory _$Me([void Function(MeBuilder)? updates]) =>
      (MeBuilder()..update(updates))._build();

  _$Me._(
      {this.displayName,
      this.email,
      this.avatarUrl,
      required this.language,
      required this.currency,
      required this.notificationsEnabled})
      : super._();
  @override
  Me rebuild(void Function(MeBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  MeBuilder toBuilder() => MeBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is Me &&
        displayName == other.displayName &&
        email == other.email &&
        avatarUrl == other.avatarUrl &&
        language == other.language &&
        currency == other.currency &&
        notificationsEnabled == other.notificationsEnabled;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, displayName.hashCode);
    _$hash = $jc(_$hash, email.hashCode);
    _$hash = $jc(_$hash, avatarUrl.hashCode);
    _$hash = $jc(_$hash, language.hashCode);
    _$hash = $jc(_$hash, currency.hashCode);
    _$hash = $jc(_$hash, notificationsEnabled.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'Me')
          ..add('displayName', displayName)
          ..add('email', email)
          ..add('avatarUrl', avatarUrl)
          ..add('language', language)
          ..add('currency', currency)
          ..add('notificationsEnabled', notificationsEnabled))
        .toString();
  }
}

class MeBuilder implements Builder<Me, MeBuilder> {
  _$Me? _$v;

  String? _displayName;
  String? get displayName => _$this._displayName;
  set displayName(String? displayName) => _$this._displayName = displayName;

  String? _email;
  String? get email => _$this._email;
  set email(String? email) => _$this._email = email;

  String? _avatarUrl;
  String? get avatarUrl => _$this._avatarUrl;
  set avatarUrl(String? avatarUrl) => _$this._avatarUrl = avatarUrl;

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

  MeBuilder() {
    Me._defaults(this);
  }

  MeBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _displayName = $v.displayName;
      _email = $v.email;
      _avatarUrl = $v.avatarUrl;
      _language = $v.language;
      _currency = $v.currency;
      _notificationsEnabled = $v.notificationsEnabled;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(Me other) {
    _$v = other as _$Me;
  }

  @override
  void update(void Function(MeBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  Me build() => _build();

  _$Me _build() {
    final _$result = _$v ??
        _$Me._(
          displayName: displayName,
          email: email,
          avatarUrl: avatarUrl,
          language: BuiltValueNullFieldError.checkNotNull(
              language, r'Me', 'language'),
          currency: BuiltValueNullFieldError.checkNotNull(
              currency, r'Me', 'currency'),
          notificationsEnabled: BuiltValueNullFieldError.checkNotNull(
              notificationsEnabled, r'Me', 'notificationsEnabled'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
