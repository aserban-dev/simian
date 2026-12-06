// Hand-written; kept by .openapi-generator-ignore. Covers story 8-1 AC-1 and AC-2 (epics.md).
import 'dart:convert';
import 'dart:io';

import 'package:built_value/serializer.dart';
import 'package:simian_api/simian_api.dart';
import 'package:test/test.dart';

T decode<T>(Map<String, dynamic> json) => standardSerializers.deserializeWith(
      standardSerializers.serializerForType(T)! as Serializer<T>,
      json,
    ) as T;

Map<String, dynamic> roundTrip<T>(T value) => jsonDecode(jsonEncode(
      standardSerializers.serializeWith(
        standardSerializers.serializerForType(T)! as Serializer<T>,
        value,
      ),
    )) as Map<String, dynamic>;

String op(String name) {
  final source = File('lib/src/api/default_api.dart').readAsStringSync();
  final start = source.indexOf('> $name(');
  expect(start, isNonNegative, reason: '$name missing');
  final end = source.indexOf('Future<', start + 1);
  return source.substring(start, end < 0 ? source.length : end);
}

Map<String, dynamic> reviewJson() => <String, dynamic>{
      'id': '6f1c1c2e-5a3b-4a55-9a2e-0d9d1f6a0001',
      'reviewer_label': 'Ana P.',
      'reviewer_key': 'k_abc123',
      'rating': 4,
      'comment': 'Nice and soft.',
      'created_at': '2026-12-06T10:00:00.000Z',
    };

void main() {
  test('AC-2 Review round-trips and carries no user identity', () {
    final json = reviewJson();
    final review = decode<Review>(json);
    expect(review.reviewerLabel, 'Ana P.');
    expect(review.reviewerKey, 'k_abc123');
    expect(review.rating, 4);
    expect(roundTrip(review), json);
    expect(roundTrip(review).keys.toSet(), json.keys.toSet());
    for (final key in roundTrip(review).keys) {
      for (final banned in ['user', 'email', 'avatar']) {
        expect(key, isNot(contains(banned)), reason: key);
      }
    }
  });

  test('AC-2 Review without reviewer_label or reviewer_key is rejected', () {
    for (final field in ['reviewer_label', 'reviewer_key']) {
      final json = reviewJson()..remove(field);
      expect(() => decode<Review>(json), throwsA(isA<DeserializationError>()),
          reason: field);
    }
  });

  test('AC-2 ReviewPage round-trips with next_cursor null and a cursor', () {
    for (final cursor in <String?>[null, 'opaque-cursor']) {
      final json = <String, dynamic>{
        'items': [reviewJson()],
        'next_cursor': cursor,
      };
      final page = decode<ReviewPage>(json);
      expect(page.items.length, 1);
      expect(page.nextCursor, cursor);
      expect(roundTrip(page), json);
    }
  });

  test('AC-2 ReviewInput round-trips', () {
    final json = <String, dynamic>{'rating': 5, 'comment': 'Great'};
    final input = decode<ReviewInput>(json);
    expect(input.rating, 5);
    expect(input.comment, 'Great');
    expect(roundTrip(input), json);
  });

  test('AC-1 WishlistList round-trips product summaries', () {
    final json = <String, dynamic>{
      'items': [
        {
          'id': '6f1c1c2e-5a3b-4a55-9a2e-0d9d1f6a0002',
          'name': 'Plush',
          'price_eur_minor': 1999,
          'original_price_eur_minor': null,
          'discount_percentage': null,
          'rating_average': null,
          'rating_count': 0,
          'primary_image': null,
        }
      ],
    };
    final list = decode<WishlistList>(json);
    expect(list.items.single.name, 'Plush');
    expect(roundTrip(list), json);
    expect(roundTrip(decode<WishlistList>({'items': []})), {'items': []});
  });

  test('AC-1 wishlist calls use the right verbs, paths and both schemes', () {
    final expected = {
      'listWishlist': ['GET', '/me/wishlist'],
      'getWishlistEntry': ['GET', '/me/wishlist/'],
      'saveWishlistEntry': ['PUT', '/me/wishlist/'],
      'removeWishlistEntry': ['DELETE', '/me/wishlist/'],
    };
    expected.forEach((name, spec) {
      final body = op(name);
      expect(body, contains("method: r'${spec[0]}'"), reason: name);
      expect(body, contains(spec[1]), reason: name);
      expect(body, contains("'name': 'bearerAuth'"), reason: name);
      expect(body, contains("'name': 'appCheck'"), reason: name);
    });
    for (final name in [
      'getWishlistEntry',
      'saveWishlistEntry',
      'removeWishlistEntry'
    ]) {
      expect(op(name), isNot(contains('_bodyData')), reason: name);
    }
  });

  test('AC-2 review calls use the right verbs and bodies', () {
    final list = op('listProductReviews');
    expect(list, contains("method: r'GET'"));
    expect(list, contains('cursor'));
    expect(list, isNot(contains("'name': 'bearerAuth'")),
        reason: 'public list');

    final mine = op('getMyReview');
    expect(mine, contains("method: r'GET'"));
    expect(mine, contains("'name': 'bearerAuth'"));

    final put = op('putMyReview');
    expect(put, contains("method: r'PUT'"));
    expect(put, contains('ReviewInput'));
    expect(put, contains("'name': 'bearerAuth'"));
    expect(put, contains("'name': 'appCheck'"));

    final report = op('reportReview');
    expect(report, contains("method: r'POST'"));
    expect(report, contains('/report'));
    expect(report, isNot(contains('_bodyData')), reason: 'no body');
    expect(report, contains("'name': 'bearerAuth'"));
  });
}
