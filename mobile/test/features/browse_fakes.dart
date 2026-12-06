import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:drift/native.dart';
import 'package:flutter/material.dart';
import 'package:flutter_cache_manager/flutter_cache_manager.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/app.dart';
import 'package:simian/core/api/simian_client.dart';
import 'package:simian/core/config/app_config.dart';
import 'package:simian/core/currency/currency_preference.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/cache_then_network.dart';

/// A canned response: [status] and a JSON [body].
typedef FakeResponse = ({int status, Object? body});

/// Answers each request from a handler; never touches the network (T-3).
class FakeApiAdapter implements HttpClientAdapter {
  FakeApiAdapter(this.handler);

  final FutureOr<FakeResponse> Function(RequestOptions request) handler;
  final requests = <RequestOptions>[];

  @override
  Future<ResponseBody> fetch(
    RequestOptions options,
    Stream<Uint8List>? requestStream,
    Future<void>? cancelFuture,
  ) async {
    requests.add(options);
    final r = await handler(options);
    return ResponseBody.fromString(
      jsonEncode(r.body),
      r.status,
      headers: {
        Headers.contentTypeHeader: [Headers.jsonContentType],
      },
    );
  }

  @override
  void close({bool force = false}) {}
}

/// How the fake image cache answers.
enum FakeImageMode { pending, fail }

/// Records requested image URLs; images never load ([FakeImageMode.pending])
/// or always fail ([FakeImageMode.fail]).
class FakeCacheManager implements BaseCacheManager {
  FakeCacheManager({this.mode = FakeImageMode.pending});

  final FakeImageMode mode;
  final urls = <String>[];

  @override
  Stream<FileResponse> getFileStream(
    String url, {
    String? key,
    Map<String, String>? headers,
    bool withProgress = false,
  }) {
    urls.add(url);
    return switch (mode) {
      FakeImageMode.pending => StreamController<FileResponse>().stream,
      FakeImageMode.fail => Stream.error(const HttpException('fake')),
    };
  }

  @override
  dynamic noSuchMethod(Invocation invocation) => super.noSuchMethod(invocation);
}

const cdnBase = 'https://cdn.test/';

Map<String, Object?> image(String id) => {
  'thumbnail_path': 'thumb/$id.jpg',
  'detail_path': 'detail/$id.jpg',
  'alt_text': 'Alt $id',
};

Map<String, Object?> productJson(
  String id, {
  int price = 1999,
  int? original,
  int? discount,
  double? average,
  int count = 0,
}) => {
  'id': id,
  'name': 'Product $id',
  'price_eur_minor': price,
  'original_price_eur_minor': ?original,
  'discount_percentage': ?discount,
  'rating_average': ?average,
  'rating_count': count,
  'primary_image': image(id),
};

/// Eight top categories; `c1` has subcategories `s1` and `s2`.
Map<String, Object?> categoriesJson() => {
  'items': [
    for (var i = 1; i <= 8; i++)
      {
        'id': 'c$i',
        'name': 'Category $i',
        'image': image('c$i'),
        'children': i == 1
            ? [
                {'id': 's1', 'name': 'Sub 1', 'image': image('s1')},
                {'id': 's2', 'name': 'Sub 2', 'image': image('s2')},
              ]
            : [],
      },
  ],
};

/// Two pages for every listing; page 2 repeats `p3`.
FakeResponse productPage(String? cursor) => cursor == null
    ? (
        status: 200,
        body: {
          'items': [productJson('p1'), productJson('p2'), productJson('p3')],
          'next_cursor': 'c1',
        },
      )
    : (
        status: 200,
        body: {
          'items': [productJson('p3'), productJson('p4')],
          'next_cursor': null,
        },
      );

Map<String, Object?> productDetailJson(String id) => {
  ...productJson(id, original: 2499, discount: 20, average: 4.5, count: 12),
  'description': 'Description of $id',
  'images': [for (var i = 1; i <= 4; i++) image('$id-$i')],
}..remove('primary_image');

/// The default fake API: categories, two-page listings and product details.
FakeResponse defaultHandler(RequestOptions r) {
  if (r.path == '/categories') return (status: 200, body: categoriesJson());
  if (r.path == '/products') {
    return productPage(r.queryParameters['cursor'] as String?);
  }
  if (r.path.startsWith('/products/')) {
    return (status: 200, body: productDetailJson(r.path.split('/').last));
  }
  return (status: 404, body: {'code': 'not_found'});
}

/// The fixed time every test reads from [clockProvider] (T-5).
final fixedNow = DateTime.utc(2026, 12, 6, 12);

/// A new in-memory store (T-3); the caller closes it.
AppDatabase memoryDatabase() => AppDatabase(NativeDatabase.memory());

/// Provider overrides wiring the app to [adapter] and [cache], an in-memory
/// store ([db], or an empty one closed on dispose) and a fixed clock.
List<Override> fakeOverrides(
  FakeApiAdapter adapter,
  BaseCacheManager cache, {
  AppDatabase? db,
  DateTime Function()? now,
}) {
  final dio = Dio(BaseOptions(baseUrl: 'https://api.test'))
    ..httpClientAdapter = adapter;
  return [
    appConfigProvider.overrideWithValue(
      AppConfig(
        env: AppEnv.dev,
        apiBaseUrl: Uri.parse('https://api.test'),
        cdnBaseUrl: Uri.parse(cdnBase),
      ),
    ),
    dioProvider.overrideWithValue(dio),
    imageCacheManagerProvider.overrideWithValue(cache),
    if (db != null)
      appDatabaseProvider.overrideWithValue(db)
    else
      appDatabaseProvider.overrideWith((ref) {
        final memory = memoryDatabase();
        ref.onDispose(memory.close);
        return memory;
      }),
    clockProvider.overrideWithValue(now ?? () => fixedNow),
    // Euro prices unless a test overrides the region.
    deviceRegionProvider.overrideWithValue('ES'),
  ];
}

/// A phone-sized view tall enough to build all eight category tiles.
const tallPhone = Size(400, 1400);

/// Pumps the app on a phone-sized view with the fake API.
Future<ProviderContainer> pumpBrowseApp(
  WidgetTester tester, {
  FakeApiAdapter? adapter,
  BaseCacheManager? cache,
  AppDatabase? db,
  List<Override> extra = const [],
  Size size = const Size(400, 800),
  Locale locale = const Locale('en'),
  bool settle = true,
}) async {
  // Image providers are keyed by URL: drop images pending from earlier tests
  // so each test sees its own cache manager.
  PaintingBinding.instance.imageCache
    ..clear()
    ..clearLiveImages();
  tester.view.physicalSize = size;
  tester.view.devicePixelRatio = 1;
  tester.platformDispatcher.localesTestValue = [locale];
  addTearDown(tester.view.reset);
  addTearDown(tester.platformDispatcher.clearLocalesTestValue);
  final container = ProviderContainer(
    overrides: [
      ...fakeOverrides(
        adapter ?? FakeApiAdapter(defaultHandler),
        cache ?? FakeCacheManager(),
        db: db,
      ),
      ...extra,
    ],
  );
  addTearDown(container.dispose);
  await tester.pumpWidget(
    UncontrolledProviderScope(container: container, child: const SimianApp()),
  );
  if (settle) await tester.pumpAndSettle();
  return container;
}
