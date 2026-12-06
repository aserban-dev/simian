import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/api/simian_client.dart';
import '../domain/listing_controller.dart';

/// Reads the category tree and product pages from the API.
class CatalogueRepository {
  const CatalogueRepository(this._api);

  final DefaultApi _api;

  Future<List<Category>> categories({required String lang}) async {
    final response = await _api.listCategories(lang: lang);
    return response.data!.items.toList();
  }

  Future<ProductPage> productPage({
    required String categoryId,
    String? cursor,
    required String lang,
  }) async {
    final response = await _api.listProducts(
      category: categoryId,
      cursor: cursor,
      lang: lang,
    );
    return response.data!;
  }
}

final catalogueRepositoryProvider = Provider<CatalogueRepository>(
  (ref) => CatalogueRepository(ref.watch(defaultApiProvider)),
);

/// The top categories with their subcategories, in [lang].
final categoriesProvider = FutureProvider.family<List<Category>, String>(
  (ref, lang) => ref.watch(catalogueRepositoryProvider).categories(lang: lang),
);

/// Identifies one listing: a category or subcategory in a language.
typedef ListingKey = ({String categoryId, String lang});

final listingControllerProvider = StateNotifierProvider.autoDispose
    .family<ListingController, ListingState, ListingKey>((ref, key) {
      final repository = ref.watch(catalogueRepositoryProvider);
      return ListingController(
        (cursor) => repository.productPage(
          categoryId: key.categoryId,
          cursor: cursor,
          lang: key.lang,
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
