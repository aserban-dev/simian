import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/api/simian_client.dart';
import '../../../core/store/cache_then_network.dart';
import '../domain/listing_controller.dart';

/// Reads the category tree and product pages: cache first, then the API
/// when the cached entry is missing or older than [cacheTtl] (AD-11, FR-40).
class CatalogueRepository {
  const CatalogueRepository(this._api, this._cache, this._now);

  final DefaultApi _api;
  final CacheStore _cache;
  final DateTime Function() _now;

  Stream<List<Category>> categories({
    required String lang,
    bool force = false,
  }) => cacheThenNetwork<CategoryList>(
    store: _cache,
    key: 'categories:$lang',
    fetch: () async => (await _api.listCategories(lang: lang)).data!,
    encode: (v) => jsonEncode(
      standardSerializers.serializeWith(CategoryList.serializer, v),
    ),
    decode: (b) => standardSerializers.deserializeWith(
      CategoryList.serializer,
      jsonDecode(b),
    )!,
    now: _now,
    force: force,
  ).map((list) => list.items.toList());

  /// Fetches the categories even when the cache is fresh and upserts them.
  /// A failed fetch leaves the cache as it was; it throws only when nothing
  /// was cached.
  Future<void> refreshCategories({required String lang}) =>
      categories(lang: lang, force: true).last;

  Stream<ProductPage> productPage({
    required String categoryId,
    String? cursor,
    required String lang,
    bool force = false,
  }) => cacheThenNetwork<ProductPage>(
    store: _cache,
    key: 'products:$categoryId:$lang:${cursor ?? ''}',
    fetch: () async => (await _api.listProducts(
      category: categoryId,
      cursor: cursor,
      lang: lang,
    )).data!,
    encode: (v) => jsonEncode(
      standardSerializers.serializeWith(ProductPage.serializer, v),
    ),
    decode: (b) => standardSerializers.deserializeWith(
      ProductPage.serializer,
      jsonDecode(b),
    )!,
    now: _now,
    force: force,
  );
}

final catalogueRepositoryProvider = Provider<CatalogueRepository>(
  (ref) => CatalogueRepository(
    ref.watch(defaultApiProvider),
    ref.watch(cacheStoreProvider),
    ref.watch(clockProvider),
  ),
);

/// The top categories with their subcategories, in [lang]: the cached tree
/// at once, then the fetched one when the cache was missing or expired.
final categoriesProvider = StreamProvider.family<List<Category>, String>(
  (ref, lang) => ref.watch(catalogueRepositoryProvider).categories(lang: lang),
);

/// Identifies one listing: a category or subcategory in a language.
typedef ListingKey = ({String categoryId, String lang});

final listingControllerProvider = StateNotifierProvider.autoDispose
    .family<ListingController, ListingState, ListingKey>((ref, key) {
      final repository = ref.watch(catalogueRepositoryProvider);
      return ListingController(
        (cursor, {force = false}) => repository.productPage(
          categoryId: key.categoryId,
          cursor: cursor,
          lang: key.lang,
          force: force,
        ),
      );
    });

/// The name of the category or subcategory [id] in [categories], if any.
String? categoryName(List<Category> categories, String id) {
  for (final c in categories) {
    if (c.id == id) return c.name;
    for (final s in c.children) {
      if (s.id == id) return s.name;
    }
  }
  return null;
}
