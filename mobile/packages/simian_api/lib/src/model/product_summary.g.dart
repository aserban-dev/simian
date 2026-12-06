// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'product_summary.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

class _$ProductSummary extends ProductSummary {
  @override
  final String id;
  @override
  final String name;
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
  final CdnImage? primaryImage;

  factory _$ProductSummary([void Function(ProductSummaryBuilder)? updates]) =>
      (ProductSummaryBuilder()..update(updates))._build();

  _$ProductSummary._(
      {required this.id,
      required this.name,
      required this.priceEurMinor,
      this.originalPriceEurMinor,
      this.discountPercentage,
      this.ratingAverage,
      required this.ratingCount,
      this.primaryImage})
      : super._();
  @override
  ProductSummary rebuild(void Function(ProductSummaryBuilder) updates) =>
      (toBuilder()..update(updates)).build();

  @override
  ProductSummaryBuilder toBuilder() => ProductSummaryBuilder()..replace(this);

  @override
  bool operator ==(Object other) {
    if (identical(other, this)) return true;
    return other is ProductSummary &&
        id == other.id &&
        name == other.name &&
        priceEurMinor == other.priceEurMinor &&
        originalPriceEurMinor == other.originalPriceEurMinor &&
        discountPercentage == other.discountPercentage &&
        ratingAverage == other.ratingAverage &&
        ratingCount == other.ratingCount &&
        primaryImage == other.primaryImage;
  }

  @override
  int get hashCode {
    var _$hash = 0;
    _$hash = $jc(_$hash, id.hashCode);
    _$hash = $jc(_$hash, name.hashCode);
    _$hash = $jc(_$hash, priceEurMinor.hashCode);
    _$hash = $jc(_$hash, originalPriceEurMinor.hashCode);
    _$hash = $jc(_$hash, discountPercentage.hashCode);
    _$hash = $jc(_$hash, ratingAverage.hashCode);
    _$hash = $jc(_$hash, ratingCount.hashCode);
    _$hash = $jc(_$hash, primaryImage.hashCode);
    _$hash = $jf(_$hash);
    return _$hash;
  }

  @override
  String toString() {
    return (newBuiltValueToStringHelper(r'ProductSummary')
          ..add('id', id)
          ..add('name', name)
          ..add('priceEurMinor', priceEurMinor)
          ..add('originalPriceEurMinor', originalPriceEurMinor)
          ..add('discountPercentage', discountPercentage)
          ..add('ratingAverage', ratingAverage)
          ..add('ratingCount', ratingCount)
          ..add('primaryImage', primaryImage))
        .toString();
  }
}

class ProductSummaryBuilder
    implements Builder<ProductSummary, ProductSummaryBuilder> {
  _$ProductSummary? _$v;

  String? _id;
  String? get id => _$this._id;
  set id(String? id) => _$this._id = id;

  String? _name;
  String? get name => _$this._name;
  set name(String? name) => _$this._name = name;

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

  CdnImageBuilder? _primaryImage;
  CdnImageBuilder get primaryImage =>
      _$this._primaryImage ??= CdnImageBuilder();
  set primaryImage(CdnImageBuilder? primaryImage) =>
      _$this._primaryImage = primaryImage;

  ProductSummaryBuilder() {
    ProductSummary._defaults(this);
  }

  ProductSummaryBuilder get _$this {
    final $v = _$v;
    if ($v != null) {
      _id = $v.id;
      _name = $v.name;
      _priceEurMinor = $v.priceEurMinor;
      _originalPriceEurMinor = $v.originalPriceEurMinor;
      _discountPercentage = $v.discountPercentage;
      _ratingAverage = $v.ratingAverage;
      _ratingCount = $v.ratingCount;
      _primaryImage = $v.primaryImage?.toBuilder();
      _$v = null;
    }
    return this;
  }

  @override
  void replace(ProductSummary other) {
    _$v = other as _$ProductSummary;
  }

  @override
  void update(void Function(ProductSummaryBuilder)? updates) {
    if (updates != null) updates(this);
  }

  @override
  ProductSummary build() => _build();

  _$ProductSummary _build() {
    _$ProductSummary _$result;
    try {
      _$result = _$v ??
          _$ProductSummary._(
            id: BuiltValueNullFieldError.checkNotNull(
                id, r'ProductSummary', 'id'),
            name: BuiltValueNullFieldError.checkNotNull(
                name, r'ProductSummary', 'name'),
            priceEurMinor: BuiltValueNullFieldError.checkNotNull(
                priceEurMinor, r'ProductSummary', 'priceEurMinor'),
            originalPriceEurMinor: originalPriceEurMinor,
            discountPercentage: discountPercentage,
            ratingAverage: ratingAverage,
            ratingCount: BuiltValueNullFieldError.checkNotNull(
                ratingCount, r'ProductSummary', 'ratingCount'),
            primaryImage: _primaryImage?.build(),
          );
    } catch (_) {
      late String _$failedField;
      try {
        _$failedField = 'primaryImage';
        _primaryImage?.build();
      } catch (e) {
        throw BuiltValueNestedFieldError(
            r'ProductSummary', _$failedField, e.toString());
      }
      rethrow;
    }
    replace(_$result);
    return _$result;
  }
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
