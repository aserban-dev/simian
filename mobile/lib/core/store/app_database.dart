import 'package:drift/drift.dart';
import 'package:drift_flutter/drift_flutter.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

part 'app_database.g.dart';

/// The two data scopes of the one local store (AD-11).
enum StoreScope {
  /// Cached catalogue data and device settings; survives sign-out.
  catalogue,

  /// Data owned by the signed-in user; cleared on sign-out.
  user,
}

/// `catalogue` scope: cached configuration values.
class ConfigEntries extends Table {
  TextColumn get key => text()();
  TextColumn get value => text()();

  @override
  Set<Column<Object>> get primaryKey => {key};
}

/// `catalogue` scope: cached API responses (cache-then-network, AD-11).
/// [body] is the JSON of the cached value; [fetchedAt] is in epoch ms.
class CacheEntries extends Table {
  TextColumn get key => text()();
  TextColumn get body => text()();
  IntColumn get fetchedAt => integer()();

  @override
  Set<Column<Object>> get primaryKey => {key};
}

/// `user` scope: per-user values.
class UserEntries extends Table {
  TextColumn get key => text()();
  TextColumn get value => text()();

  @override
  Set<Column<Object>> get primaryKey => {key};
}

/// The only place Drift tables are defined.
@DriftDatabase(tables: [ConfigEntries, CacheEntries, UserEntries])
class AppDatabase extends _$AppDatabase {
  AppDatabase(super.executor);

  @override
  int get schemaVersion => 2;

  @override
  MigrationStrategy get migration => MigrationStrategy(
    onUpgrade: (m, from, to) async {
      if (from < 2) await m.createTable(cacheEntries);
    },
  );

  /// The scope of every table; a test checks no table is missing.
  static const tableScopes = {
    'config_entries': StoreScope.catalogue,
    'cache_entries': StoreScope.catalogue,
    'user_entries': StoreScope.user,
  };

  /// Deletes every row of [scope]'s tables and leaves other scopes untouched.
  Future<void> clearScope(StoreScope scope) => transaction(() async {
    for (final table in allTables) {
      final tableScope = tableScopes[table.actualTableName];
      if (tableScope == null) {
        throw StateError('Table ${table.actualTableName} has no scope');
      }
      if (tableScope == scope) {
        await delete(table).go();
      }
    }
  });
}

final appDatabaseProvider = Provider<AppDatabase>((ref) {
  final db = AppDatabase(driftDatabase(name: 'simian'));
  ref.onDispose(db.close);
  return db;
});
