import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:simian_api/simian_api.dart';

import '../../../core/api/simian_client.dart';

/// Reads one product's detail from the API.
class ProductRepository {
  const ProductRepository(this._api);

  final DefaultApi _api;

  Future<ProductDetail> product({
    required String id,
    required String lang,
  }) async {
    final response = await _api.getProduct(id: id, lang: lang);
    return response.data!;
  }
}

final productRepositoryProvider = Provider<ProductRepository>(
  (ref) => ProductRepository(ref.watch(defaultApiProvider)),
);

/// Identifies one product detail: a product id in a language.
typedef ProductKey = ({String id, String lang});

final productDetailProvider = FutureProvider.autoDispose
    .family<ProductDetail, ProductKey>(
      (ref, key) => ref
          .watch(productRepositoryProvider)
          .product(id: key.id, lang: key.lang),
    );
