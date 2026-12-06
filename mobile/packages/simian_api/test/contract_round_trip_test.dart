// Hand-written; kept by .openapi-generator-ignore. Covers AC-3 round-trips.
import 'dart:convert';

import 'package:built_value/serializer.dart';
import 'package:simian_api/simian_api.dart';
import 'package:test/test.dart';

T decode<T>(Map<String, dynamic> json) => standardSerializers.deserializeWith(
      standardSerializers.serializerForType(T)! as Serializer<T>,
      json,
    ) as T;

Object? encode<T>(T value) => standardSerializers.serializeWith(
      standardSerializers.serializerForType(T)! as Serializer<T>,
      value,
    );

Map<String, dynamic> roundTripJson(Object? encoded) =>
    jsonDecode(jsonEncode(encoded)) as Map<String, dynamic>;

void main() {
  test('AC-3 null product fields decode to null and re-encode as null', () {
    final json = <String, dynamic>{
      'id': '0b5f5a53-6a0a-4c35-9a3e-2d3b4c5d6e7f',
      'name': 'Banana',
      'price_eur_minor': 199,
      'original_price_eur_minor': null,
      'discount_percentage': null,
      'rating_average': null,
      'rating_count': 0,
      'primary_image': null,
    };
    final product = decode<ProductSummary>(json);
    expect(product.originalPriceEurMinor, isNull);
    expect(product.discountPercentage, isNull);
    expect(product.ratingAverage, isNull);
    expect(product.primaryImage, isNull);
    expect(product.priceEurMinor, 199);
    expect(product.ratingCount, 0);
    expect(
      roundTripJson(encode<ProductSummary>(product)),
      json,
    );
  });

  test('AC-3 null next_cursor round-trips on the last page', () {
    final json = <String, dynamic>{'items': <dynamic>[], 'next_cursor': null};
    final page = decode<ProductPage>(json);
    expect(page.nextCursor, isNull);
    expect(roundTripJson(encode<ProductPage>(page)), json);
  });

  test('AC-2 AC-3 known problem code round-trips', () {
    final json = <String, dynamic>{
      'type': 'about:blank',
      'title': 'Conflict',
      'status': 409,
      'code': 'price_changed',
    };
    final problem = decode<Problem>(json);
    expect(problem.code, ProblemCode.priceChanged);
    expect(roundTripJson(encode<Problem>(problem))['code'], 'price_changed');
  });

  test('AC-2 AC-3 unknown problem code decodes to the unknown-default case',
      () {
    final problem = decode<Problem>({
      'type': 'about:blank',
      'title': 'Teapot',
      'status': 418,
      'code': 'teapot',
    });
    expect(problem.code, ProblemCode.unknownDefaultOpenApi);
  });

  test('AC-1 AC-3 category image is nullable and holds CDN paths', () {
    final json = <String, dynamic>{
      'items': [
        {
          'id': '1c4f2a8e-0d6b-4b8e-9a51-7f3e2d1c0b9a',
          'name': 'Fruit',
          'image': {
            'thumbnail_path': 'categories/fruit/thumb.webp',
            'detail_path': 'categories/fruit/detail.webp',
            'alt_text': 'A bowl of fruit',
          },
          'children': [
            {
              'id': '2d5a3b9f-1e7c-4c9f-8b62-8a4f3e2d1c0b',
              'name': 'Bananas',
              'image': null,
            },
          ],
        },
      ],
    };
    final list = decode<CategoryList>(json);
    expect(
        list.items.first.image?.thumbnailPath, 'categories/fruit/thumb.webp');
    expect(list.items.first.children.first.image, isNull);
    expect(roundTripJson(encode<CategoryList>(list)), json);
  });
}
