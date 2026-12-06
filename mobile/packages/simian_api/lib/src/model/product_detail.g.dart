// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'product_detail.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$ProductDetail extends ProductDetail {
  @override
  final String id;
  @override
  final String name;
  @override
  final String description;
  @override
  final int priceEurMinor;
  @override
  final int? originalPriceEurMinor;
  @override
  final int? discountPercentage;
  @override
  final double? ratingAverage;
  @override
  final int ratingCount;
  @override
  final BuiltList<CdnImage> images;

  factory _$ProductDetail([void Function(ProductDetailBuilder)? updates]) =>
      (ProductDetailBuilder()..update(updates))._build();

  _$ProductDetail._(
      {required this.id,
      required this.name,
      required this.description,
      required this.priceEurMinor,
      this.originalPriceEurMinor,
      this.discountPercentage,
      this.ratingAverage,
      required this.ratingCount,
      required this.images})
      : super._();
  @override
  ProductDetail rebuild(void Function(ProductDetailBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  ProductDetailBuilder toBuilder() => ProductDetailBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is ProductDetail &&
        id == other.id &&
        name == other.name &&
        description == other.description &&
        priceEurMinor == other.priceEurMinor &&
        originalPriceEurMinor == other.originalPriceEurMinor &&
        discountPercentage == other.discountPercentage &&
        ratingAverage == other.ratingAverage &&
        ratingCount == other.ratingCount &&
        images == other.images;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, id.hashCode);
    _$hash = $jc(_$hash, name.hashCode);
    _$hash = $jc(_$hash, description.hashCode);
    _$hash = $jc(_$hash, priceEurMinor.hashCode);
    _$hash = $jc(_$hash, originalPriceEurMinor.hashCode);
    _$hash = $jc(_$hash, discountPercentage.hashCode);
    _$hash = $jc(_$hash, ratingAverage.hashCode);
    _$hash = $jc(_$hash, ratingCount.hashCode);
    _$hash = $jc(_$hash, images.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'ProductDetail')
          ..add('id', id)
          ..add('name', name)
          ..add('description', description)
          ..add('priceEurMinor', priceEurMinor)
          ..add('originalPriceEurMinor', originalPriceEurMinor)
          ..add('discountPercentage', discountPercentage)
          ..add('ratingAverage', ratingAverage)
          ..add('ratingCount', ratingCount)
          ..add('images', images))
        .toString();
  }
}

class ProductDetailBuilder
    implements Builder<ProductDetail, ProductDetailBuilder> {
  _$ProductDetail? _$v;

  String? _id;
  String? get id => _$this._id;
  set id(String? id) => _$this._id = id;

  String? _name;
  String? get name => _$this._name;
  set name(String? name) => _$this._name = name;

  String? _description;
  String? get description => _$this._description;
  set description(String? description) => _$this._description = description;

  int? _priceEurMinor;
  int? get priceEurMinor => _$this._priceEurMinor;
  set priceEurMinor(int? priceEurMinor) =>
      _$this._priceEurMinor = priceEurMinor;

  int? _originalPriceEurMinor;
  int? get originalPriceEurMinor => _$this._originalPriceEurMinor;
  set originalPriceEurMinor(int? originalPriceEurMinor) =>
      _$this._originalPriceEurMinor = originalPriceEurMinor;

  int? _discountPercentage;
  int? get discountPercentage => _$this._discountPercentage;
  set discountPercentage(int? discountPercentage) =>
      _$this._discountPercentage = discountPercentage;

  double? _ratingAverage;
  double? get ratingAverage => _$this._ratingAverage;
  set ratingAverage(double? ratingAverage) =>
      _$this._ratingAverage = ratingAverage;

  int? _ratingCount;
  int? get ratingCount => _$this._ratingCount;
  set ratingCount(int? ratingCount) => _$this._ratingCount = ratingCount;

  ListBuilder<CdnImage>? _images;
  ListBuilder<CdnImage> get images =>
      _$this._images ??= ListBuilder<CdnImage>();
  set images(ListBuilder<CdnImage>? images) => _$this._images = images;

  ProductDetailBuilder() {
    ProductDetail._defaults(this);
  }

  ProductDetailBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _id = $v.id;
      _name = $v.name;
      _description = $v.description;
      _priceEurMinor = $v.priceEurMinor;
      _originalPriceEurMinor = $v.originalPriceEurMinor;
      _discountPercentage = $v.discountPercentage;
      _ratingAverage = $v.ratingAverage;
      _ratingCount = $v.ratingCount;
      _images = $v.images.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(ProductDetail other) {
    _$v = other as _$ProductDetail;
  }

  @override
  void update(void Function(ProductDetailBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  ProductDetail build() => _build();

  _$ProductDetail _build() {
    _$ProductDetail _$result;
    try {
      _$result = _$v ??
          _$ProductDetail._(
            id: BuiltValueNullFieldError.checkNotNull(
                id, r'ProductDetail', 'id'),
            name: BuiltValueNullFieldError.checkNotNull(
                name, r'ProductDetail', 'name'),
            description: BuiltValueNullFieldError.checkNotNull(
                description, r'ProductDetail', 'description'),
            priceEurMinor: BuiltValueNullFieldError.checkNotNull(
                priceEurMinor, r'ProductDetail', 'priceEurMinor'),
            originalPriceEurMinor: originalPriceEurMinor,
            discountPercentage: discountPercentage,
            ratingAverage: ratingAverage,
            ratingCount: BuiltValueNullFieldError.checkNotNull(
                ratingCount, r'ProductDetail', 'ratingCount'),
            images: images.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'images';
        images.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'ProductDetail', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
