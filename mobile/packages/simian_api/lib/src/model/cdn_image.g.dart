// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'cdn_image.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$CdnImage extends CdnImage {
  @override
  final String thumbnailPath;
  @override
  final String detailPath;
  @override
  final String altText;

  factory _$CdnImage([void Function(CdnImageBuilder)? updates]) =>
      (CdnImageBuilder()..update(updates))._build();

  _$CdnImage._(
      {required this.thumbnailPath,
      required this.detailPath,
      required this.altText})
      : super._();
  @override
  CdnImage rebuild(void Function(CdnImageBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  CdnImageBuilder toBuilder() => CdnImageBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is CdnImage &&
        thumbnailPath == other.thumbnailPath &&
        detailPath == other.detailPath &&
        altText == other.altText;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, thumbnailPath.hashCode);
    _$hash = $jc(_$hash, detailPath.hashCode);
    _$hash = $jc(_$hash, altText.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'CdnImage')
          ..add('thumbnailPath', thumbnailPath)
          ..add('detailPath', detailPath)
          ..add('altText', altText))
        .toString();
  }
}

class CdnImageBuilder implements Builder<CdnImage, CdnImageBuilder> {
  _$CdnImage? _$v;

  String? _thumbnailPath;
  String? get thumbnailPath => _$this._thumbnailPath;
  set thumbnailPath(String? thumbnailPath) =>
      _$this._thumbnailPath = thumbnailPath;

  String? _detailPath;
  String? get detailPath => _$this._detailPath;
  set detailPath(String? detailPath) => _$this._detailPath = detailPath;

  String? _altText;
  String? get altText => _$this._altText;
  set altText(String? altText) => _$this._altText = altText;

  CdnImageBuilder() {
    CdnImage._defaults(this);
  }

  CdnImageBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _thumbnailPath = $v.thumbnailPath;
      _detailPath = $v.detailPath;
      _altText = $v.altText;
      _$v = null;
    }
    return this;
  }

  @override
  void replace(CdnImage other) {
    _$v = other as _$CdnImage;
  }

  @override
  void update(void Function(CdnImageBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  CdnImage build() => _build();

  _$CdnImage _build() {
    final _$result = _$v ??
        _$CdnImage._(
          thumbnailPath: BuiltValueNullFieldError.checkNotNull(
              thumbnailPath, r'CdnImage', 'thumbnailPath'),
          detailPath: BuiltValueNullFieldError.checkNotNull(
              detailPath, r'CdnImage', 'detailPath'),
          altText: BuiltValueNullFieldError.checkNotNull(
              altText, r'CdnImage', 'altText'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
