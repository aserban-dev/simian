import 'dart:io';

import 'package:drift/drift.dart' show Variable;
import 'package:drift/native.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/store/app_database.dart';
import 'package:simian/core/store/cache_then_network.dart';

void main() {
  late AppDatabase db;
  late CacheStore store;
  final now = DateTime.utc(2026, 12, 6, 12);
  var fetches = 0;

  setUp(() {
    db = AppDatabase(NativeDatabase.memory());
    store = CacheStore(db);
    fetches = 0;
  });
  tearDown(() => db.close());

  Stream<String> run({
    required Future<String> Function() fetch,
    bool force = false,
  }) => cacheThenNetwork<String>(
    store: store,
    key: 'k',
    fetch: () {
      fetches++;
      return fetch();
    },
    encode: (v) => v,
    decode: (b) => b,
    now: () => now,
    force: force,
  );

  Future<String> online() async => 'fresh';
  Future<String> offline() async => throw StateError('no signal');

  test('AC-1 a fresh entry is emitted and not refetched', () async {
    await store.put('k', 'cached', now.subtract(const Duration(hours: 23)));
    expect(await run(fetch: online).toList(), ['cached']);
    expect(fetches, 0);
  });

  test('AC-1 an expired entry is emitted, then the fetched value is '
      'emitted and upserted', () async {
    await store.put('k', 'cached', now.subtract(cacheTtl));
    expect(await run(fetch: online).toList(), ['cached', 'fresh']);
    final row = await store.read('k');
    expect(row!.body, 'fresh');
    expect(row.fetchedAt, now);
  });

  test('AC-2 an expired entry still shows when the fetch fails', () async {
    await store.put('k', 'cached', now.subtract(const Duration(days: 3)));
    expect(await run(fetch: offline).toList(), ['cached']);
    expect((await store.read('k'))!.body, 'cached');
  });

  test('AC-2 force fetches a fresh entry and upserts it', () async {
    await store.put('k', 'cached', now.subtract(const Duration(hours: 1)));
    expect(await run(fetch: online, force: true).toList(), ['cached', 'fresh']);
    expect(fetches, 1);
    expect((await store.read('k'))!.body, 'fresh');
  });

  test('AC-2 a forced fetch that fails emits the cached value, then the '
      'error, and keeps the entry', () async {
    await store.put('k', 'cached', now.subtract(const Duration(hours: 1)));
    await expectLater(
      run(fetch: offline, force: true),
      emitsInOrder(['cached', emitsError(isStateError)]),
    );
    expect((await store.read('k'))!.body, 'cached');
  });

  test('AC-1 an entry dated in the future counts as expired', () async {
    await store.put('k', 'cached', now.add(const Duration(days: 2)));
    expect(await run(fetch: online).toList(), ['cached', 'fresh']);
    expect(fetches, 1);
  });

  test('AC-1 a v1 store upgrades to v2 with cache_entries and keeps its '
      'rows', () async {
    final dir = await Directory.systemTemp.createTemp('simian_store');
    addTearDown(() => dir.delete(recursive: true));
    final file = File('${dir.path}/store.sqlite');
    // Build a v1 file: today's schema without cache_entries, user_version 1.
    final v2 = AppDatabase(NativeDatabase(file));
    await v2.customStatement('DROP TABLE cache_entries');
    await v2.customStatement(
      'INSERT INTO user_entries (key, value) VALUES (?, ?)',
      ['u', 'kept'],
    );
    await v2.customStatement('PRAGMA user_version = 1');
    await v2.close();

    final upgraded = AppDatabase(NativeDatabase(file));
    addTearDown(upgraded.close);
    final upgradedStore = CacheStore(upgraded);
    await upgradedStore.put('k', 'v', now);
    expect((await upgradedStore.read('k'))!.body, 'v');
    final row = await upgraded
        .customSelect(
          'SELECT value FROM user_entries WHERE key = ?',
          variables: [Variable.withString('u')],
        )
        .getSingle();
    expect(row.read<String>('value'), 'kept');
  });

  test('AC-3 a cold cache with a failing fetch errors', () async {
    await expectLater(run(fetch: offline), emitsError(isStateError));
    expect(await store.read('k'), isNull);
  });

  test('AC-1 an unreadable entry counts as missing', () async {
    await store.put('k', 'bad', now);
    final s = cacheThenNetwork<int>(
      store: store,
      key: 'k',
      fetch: () async => 7,
      encode: (v) => '$v',
      decode: int.parse,
      now: () => now,
    );
    expect(await s.toList(), [7]);
  });

  test('AC-1 cache entries are in the catalogue scope', () async {
    expect(AppDatabase.tableScopes['cache_entries'], StoreScope.catalogue);
    await store.put('k', 'cached', now);
    await db.clearScope(StoreScope.user);
    expect(await store.read('k'), isNotNull);
  });
}
