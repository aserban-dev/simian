// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'product_sort.dart';

// **************************************************************************
// BuiltValueGenerator
// **************************************************************************

const ProductSort _$priceAsc = const ProductSort._('priceAsc');
const ProductSort _$priceDesc = const ProductSort._('priceDesc');
const ProductSort _$rating = const ProductSort._('rating');
const ProductSort _$newest = const ProductSort._('newest');
const ProductSort _$unknownDefaultOpenApi =
    const ProductSort._('unknownDefaultOpenApi');

ProductSort _$valueOf(String name) {
  switch (name) {
    case 'priceAsc':
      return _$priceAsc;
    case 'priceDesc':
      return _$priceDesc;
    case 'rating':
      return _$rating;
    case 'newest':
      return _$newest;
    case 'unknownDefaultOpenApi':
      return _$unknownDefaultOpenApi;
    default:
      return _$unknownDefaultOpenApi;
  }
}

final BuiltSet<ProductSort> _$values =
    BuiltSet<ProductSort>(const <ProductSort>[
  _$priceAsc,
  _$priceDesc,
  _$rating,
  _$newest,
  _$unknownDefaultOpenApi,
]);

class _$ProductSortMeta {
  const _$ProductSortMeta();
  ProductSort get priceAsc => _$priceAsc;
  ProductSort get priceDesc => _$priceDesc;
  ProductSort get rating => _$rating;
  ProductSort get newest => _$newest;
  ProductSort get unknownDefaultOpenApi => _$unknownDefaultOpenApi;
  ProductSort valueOf(String name) => _$valueOf(name);
  BuiltSet<ProductSort> get values => _$values;
}

abstract class _$ProductSortMixin {
  // ignore: non_constant_identifier_names
  _$ProductSortMeta get ProductSort => const _$ProductSortMeta();
}

Serializer<ProductSort> _$productSortSerializer = _$ProductSortSerializer();

class _$ProductSortSerializer implements PrimitiveSerializer<ProductSort> {
  static const Map<String, Object> _toWire = const <String, Object>{
    'priceAsc': 'price_asc',
    'priceDesc': 'price_desc',
    'rating': 'rating',
    'newest': 'newest',
    'unknownDefaultOpenApi': 'unknown_default_open_api',
  };
  static const Map<Object, String> _fromWire = const <Object, String>{
    'price_asc': 'priceAsc',
    'price_desc': 'priceDesc',
    'rating': 'rating',
    'newest': 'newest',
    'unknown_default_open_api': 'unknownDefaultOpenApi',
  };

  @override
  final Iterable<Type> types = const <Type>[ProductSort];
  @override
  final String wireName = 'ProductSort';

  @override
  Object serialize(Serializers serializers, ProductSort object,
          {FullType specifiedType = FullType.unspecified}) =>
      _toWire[object.name] ?? object.name;

  @override
  ProductSort deserialize(Serializers serializers, Object serialized,
          {FullType specifiedType = FullType.unspecified}) =>
      ProductSort.valueOf(
          _fromWire[serialized] ?? (serialized is String ? serialized : ''));
}

// ignore_for_file: deprecated_member_use_from_same_package,type=lint
