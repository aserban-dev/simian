import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../core/store/cache_then_network.dart';

/// How many recent queries are kept.
const maxRecentSearches = 10;

const _key = 'recent_searches';

/// Recent search queries, stored on the device only (FR-34, C-M2): a JSON
/// list under one `cache_entries` row, newest first. Nothing is sent to the
/// server.
class RecentSearchesRepository {
  const RecentSearchesRepository(this._cache, this._now);

  final CacheStore _cache;
  final DateTime Function() _now;

  Future<List<String>> load() async {
    try {
      final entry = await _cache.read(_key);
      if (entry == null) return const [];
      return [for (final v in jsonDecode(entry.body) as List) v as String];
    } catch (_) {
      return const [];
    }
  }

  /// Saves [query] first, dropping an earlier copy (ignoring case) and
  /// anything past [maxRecentSearches]. A blank query is ignored.
  Future<List<String>> add(String query) async {
    final q = query.trim();
    if (q.isEmpty) return load();
    final next = [
      q,
      for (final r in await load())
        if (r.toLowerCase() != q.toLowerCase()) r,
    ].take(maxRecentSearches).toList();
    return _save(next);
  }

  Future<void> clear() async {
    await _save(const []);
  }

  Future<List<String>> _save(List<String> items) async {
    try {
      await _cache.put(_key, jsonEncode(items), _now());
    } catch (_) {
      // Recents are a convenience; a failed write must not block a search.
    }
    return items;
  }
}

final recentSearchesRepositoryProvider = Provider<RecentSearchesRepository>(
  (ref) => RecentSearchesRepository(
    ref.watch(cacheStoreProvider),
    ref.watch(clockProvider),
  ),
);
