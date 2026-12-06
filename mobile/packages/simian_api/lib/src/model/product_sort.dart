//
// AUTO-GENERATED FILE, DO NOT MODIFY!
//

// ignore_for_file: unused_element
import 'package:built_collection/built_collection.dart';
import 'package:built_value/built_value.dart';
import 'package:built_value/serializer.dart';

part 'product_sort.g.dart';

class ProductSort extends EnumClass {

  /// price_asc and price_desc order by price; rating orders by rating_average, highest first, with unrated products (rating_count 0) last; newest orders by creation time, newest first. id is the final tie-break of every order, so pages never skip or repeat a product (AD-10). 
  @BuiltValueEnumConst(wireName: r'price_asc')
  static const ProductSort priceAsc = _$priceAsc;
  /// price_asc and price_desc order by price; rating orders by rating_average, highest first, with unrated products (rating_count 0) last; newest orders by creation time, newest first. id is the final tie-break of every order, so pages never skip or repeat a product (AD-10). 
  @BuiltValueEnumConst(wireName: r'price_desc')
  static const ProductSort priceDesc = _$priceDesc;
  /// price_asc and price_desc order by price; rating orders by rating_average, highest first, with unrated products (rating_count 0) last; newest orders by creation time, newest first. id is the final tie-break of every order, so pages never skip or repeat a product (AD-10). 
  @BuiltValueEnumConst(wireName: r'rating')
  static const ProductSort rating = _$rating;
  /// price_asc and price_desc order by price; rating orders by rating_average, highest first, with unrated products (rating_count 0) last; newest orders by creation time, newest first. id is the final tie-break of every order, so pages never skip or repeat a product (AD-10). 
  @BuiltValueEnumConst(wireName: r'newest')
  static const ProductSort newest = _$newest;
  /// price_asc and price_desc order by price; rating orders by rating_average, highest first, with unrated products (rating_count 0) last; newest orders by creation time, newest first. id is the final tie-break of every order, so pages never skip or repeat a product (AD-10). 
  @BuiltValueEnumConst(wireName: r'unknown_default_open_api', fallback: true)
  static const ProductSort unknownDefaultOpenApi = _$unknownDefaultOpenApi;

  static Serializer<ProductSort> get serializer => _$productSortSerializer;

  const ProductSort._(String name): super(name);

  static BuiltSet<ProductSort> get values => _$values;
  static ProductSort valueOf(String name) => _$valueOf(name);
}

/// Optionally, enum_class can generate a mixin to go with your enum for use
/// with Angular. It exposes your enum constants as getters. So, if you mix it
/// in to your Dart component class, the values become available to the
/// corresponding Angular template.
///
/// Trigger mixin generation by writing a line like this one next to your enum.
abstract class ProductSortMixin = Object with _$ProductSortMixin;

