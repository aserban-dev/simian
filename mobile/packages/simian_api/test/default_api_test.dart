import 'package:test/test.dart';
import 'package:simian_api/simian_api.dart';


/// tests for DefaultApi
void main() {
  final instance = SimianApi().getDefaultApi();

  group(DefaultApi, () {
    // Liveness probe
    //
    //Future getHealth() async
    test('test getHealth', () async {
      // TODO
    });

    // One product with its full detail
    //
    //Future<ProductDetail> getProduct(String id, { String lang }) async
    test('test getProduct', () async {
      // TODO
    });

    // Readiness probe
    //
    //Future getReady() async
    test('test getReady', () async {
      // TODO
    });

    // Categories with their subcategories
    //
    //Future<CategoryList> listCategories({ String lang }) async
    test('test listCategories', () async {
      // TODO
    });

    // One page of products of a category
    //
    //Future<ProductPage> listProducts(String category, { String cursor, String lang }) async
    test('test listProducts', () async {
      // TODO
    });

  });
}
