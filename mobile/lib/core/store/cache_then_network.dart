import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'app_database.dart';

/// How long a cached catalogue entry counts as fresh (FR-40.AC-2,
/// [assumption] 24 h).
const cacheTtl = Duration(hours: 24);

/// The current time. Tests override it with a fixed clock (T-5).
final clockProvider = Provider<DateTime Function()>((ref) => DateTime.now);

/// One cached value: its JSON [body] and when it was fetched.
typedef CachedBody = ({String body, DateTime fetchedAt});

/// Reads and writes the `catalogue`-scope `cache_entries` table.
class CacheStore {
  const CacheStore(this._db);

  final AppDatabase _db;

  Future<CachedBody?> read(String key) async {
    final row = await (_db.select(
      _db.cacheEntries,
    )..where((t) => t.key.equals(key))).getSingleOrNull();
    if (row == null) return null;
    return (
      body: row.body,
      fetchedAt: DateTime.fromMillisecondsSinceEpoch(
        row.fetchedAt,
        isUtc: true,
      ),
    );
  }

  /// Inserts or replaces the entry for [key].
  Future<void> put(String key, String body, DateTime fetchedAt) => _db
      .into(_db.cacheEntries)
      .insertOnConflictUpdate(
        CacheEntriesCompanion.insert(
          key: key,
          body: body,
          fetchedAt: fetchedAt.millisecondsSinceEpoch,
        ),
      );
}

final cacheStoreProvider = Provider<CacheStore>(
  (ref) => CacheStore(ref.watch(appDatabaseProvider)),
);

/// Cache-then-network (AD-11): emits the cached value for [key] if there is
/// one, then fetches when the entry is missing, at least [ttl] old, or
/// [force] is set; a fetched value is upserted and emitted.
///
/// A failed fetch is swallowed when a cached value was emitted (offline shows
/// what was saved earlier) and is the stream's error otherwise. A [force]d
/// fetch always reports its failure, so a refresh can tell it failed. An
/// entry dated in the future counts as expired, and a failed cache write
/// does not hide a fetched value.
Stream<T> cacheThenNetwork<T>({
  required CacheStore store,
  required String key,
  required Future<T> Function() fetch,
  required String Function(T value) encode,
  required T Function(String body) decode,
  required DateTime Function() now,
  bool force = false,
  Duration ttl = cacheTtl,
}) async* {
  final entry = await store.read(key);
  var hasCached = false;
  if (entry != null) {
    T? cached;
    try {
      cached = decode(entry.body);
      hasCached = true;
    } catch (_) {
      // An unreadable entry counts as missing; the fetch replaces it.
    }
    if (hasCached) yield cached as T;
  }
  final age = hasCached ? now().difference(entry!.fetchedAt) : Duration.zero;
  final fresh = hasCached && !age.isNegative && age < ttl && !force;
  if (fresh) return;
  final T value;
  try {
    value = await fetch();
  } catch (_) {
    if (hasCached && !force) return;
    rethrow;
  }
  try {
    await store.put(key, encode(value), now());
  } catch (_) {
    // The fetched value is still shown; the next read fetches again.
  }
  yield value;
}
