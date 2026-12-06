import 'dart:async';

import 'package:built_collection/built_collection.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/api/simian_client.dart';
import 'package:simian/features/catalogue/domain/listing_controller.dart';
import 'package:simian/features/catalogue/domain/money.dart';
import 'package:simian_api/simian_api.dart';

ProductSummary _p(String id) => ProductSummary(
  (b) => b
    ..id = id
    ..name = id
    ..priceEurMinor = 100
    ..ratingCount = 0,
);

ProductPage _page(List<String> ids, String? next) => ProductPage(
  (b) => b
    ..items = ListBuilder(ids.map(_p))
    ..nextCursor = next,
);

void main() {
  group('AC-6 formatEurMinor', () {
    test('AC-6 1999 is €19.99 in en', () {
      expect(formatEurMinor(1999, 'en'), '€19.99');
    });
    test('AC-6 1999 is 19,99 € in es', () {
      expect(formatEurMinor(1999, 'es'), '19,99 €');
    });
    test('AC-6 whole and small amounts keep two decimals', () {
      expect(formatEurMinor(500, 'en'), '€5.00');
      expect(formatEurMinor(5, 'en'), '€0.05');
    });
  });

  group('AC-5 image plumbing', () {
    test('AC-5 image URL is the CDN base followed by the path', () {
      expect(
        cdnImageUrl(Uri.parse('https://cdn.test/'), 'thumb/a.jpg'),
        'https://cdn.test/thumb/a.jpg',
      );
      expect(
        cdnImageUrl(Uri.parse('https://cdn.test/img'), '/detail/a.jpg'),
        'https://cdn.test/img/detail/a.jpg',
      );
    });

    test('AC-1 lang is the device language when en or es, else en', () {
      expect(apiLangFor(const Locale('es', 'MX')), 'es');
      expect(apiLangFor(const Locale('en')), 'en');
      expect(apiLangFor(const Locale('fr')), 'en');
    });
  });

  group('AC-2 ListingController', () {
    test('AC-2 pages until next_cursor is null and drops duplicates', () async {
      final cursors = <String?>[];
      final c = ListingController(
        (cursor, {force = false}) => Stream.fromFuture(() async {
          cursors.add(cursor);
          return cursor == null
              ? _page(['a', 'b'], 'c1')
              : _page(['b', 'c'], null);
        }()),
      );
      await c.loadMore();
      expect(c.state.isDone, isFalse);
      await c.loadMore();
      expect(c.state.items.map((p) => p.id), ['a', 'b', 'c']);
      expect(c.state.isDone, isTrue);
      await c.loadMore();
      expect(cursors, [null, 'c1']);
    });

    test('AC-2 loadMore is a no-op while a page is loading', () async {
      final pending = Completer<ProductPage>();
      var calls = 0;
      final c = ListingController((_, {force = false}) {
        calls++;
        return Stream.fromFuture(pending.future);
      });
      final first = c.loadMore();
      expect(c.state.isLoading, isTrue);
      await c.loadMore();
      expect(calls, 1);
      pending.complete(_page(['a'], null));
      await first;
      expect(c.state.isLoading, isFalse);
    });

    test('AC-2 a failed page keeps items and retry reloads it', () async {
      var fail = true;
      final cursors = <String?>[];
      final c = ListingController(
        (cursor, {force = false}) => Stream.fromFuture(() async {
          cursors.add(cursor);
          if (cursor == 'c1' && fail) throw StateError('boom');
          return cursor == null ? _page(['a'], 'c1') : _page(['b'], null);
        }()),
      );
      await c.loadMore();
      await c.loadMore();
      expect(c.state.error, isNotNull);
      expect(c.state.items.map((p) => p.id), ['a']);
      fail = false;
      await c.loadMore();
      expect(c.state.error, isNull);
      expect(c.state.items.map((p) => p.id), ['a', 'b']);
      expect(cursors, [null, 'c1', 'c1']);
    });

    test(
      'AC-1 a later emission replaces its page and drops later pages',
      () async {
        final first = StreamController<ProductPage>();
        final c = ListingController(
          (cursor, {force = false}) =>
              cursor == null ? first.stream : Stream.value(_page(['c'], null)),
        );
        final loaded = c.loadMore();
        first.add(_page(['a'], 'c1'));
        await loaded;
        await c.loadMore();
        expect(c.state.items.map((p) => p.id), ['a', 'c']);
        first.add(_page(['a2', 'b2'], 'c1'));
        await pumpEventQueue();
        expect(c.state.items.map((p) => p.id), ['a2', 'b2']);
        expect(c.state.isDone, isFalse);
        await first.close();
        c.dispose();
      },
    );

    test(
      'AC-2 refresh forces the first page; a failure keeps the items',
      () async {
        var fail = false;
        final forced = <bool>[];
        final c = ListingController((cursor, {force = false}) {
          forced.add(force);
          if (fail) return Stream.error(StateError('offline'));
          return Stream.value(_page([force ? 'new' : 'old'], null));
        });
        await c.loadMore();
        await c.refresh();
        expect(c.state.items.map((p) => p.id), ['new']);
        fail = true;
        await c.refresh();
        expect(c.state.items.map((p) => p.id), ['new']);
        expect(c.state.error, isNull);
        expect(forced, [false, true, true]);
      },
    );
  });
}
