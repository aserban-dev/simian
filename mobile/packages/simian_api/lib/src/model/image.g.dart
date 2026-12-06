// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'image.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$Image extends Image {
  @override
  final String thumbnailPath;
  @override
  final String detailPath;
  @override
  final String altText;

  factory _$Image([void Function(ImageBuilder)? updates]) =>
      (ImageBuilder()..update(updates))._build();

  _$Image._(
      {required this.thumbnailPath,
      required this.detailPath,
      required this.altText})
      : super._();
  @override
  Image rebuild(void Function(ImageBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  ImageBuilder toBuilder() => ImageBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is Image &&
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
    return (newBuiltValueToStringHelper(r'Image')
          ..add('thumbnailPath', thumbnailPath)
          ..add('detailPath', detailPath)
          ..add('altText', altText))
        .toString();
  }
}

class ImageBuilder implements Builder<Image, ImageBuilder> {
  _$Image? _$v;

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

  ImageBuilder() {
    Image._defaults(this);
  }

  ImageBuilder get _$this {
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
  void replace(Image other) {
    _$v = other as _$Image;
  }

  @override
  void update(void Function(ImageBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  Image build() => _build();

  _$Image _build() {
    final _$result = _$v ??
        _$Image._(
          thumbnailPath: BuiltValueNullFieldError.checkNotNull(
              thumbnailPath, r'Image', 'thumbnailPath'),
          detailPath: BuiltValueNullFieldError.checkNotNull(
              detailPath, r'Image', 'detailPath'),
          altText: BuiltValueNullFieldError.checkNotNull(
              altText, r'Image', 'altText'),
        );
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
