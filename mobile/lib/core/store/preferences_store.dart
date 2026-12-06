import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'app_database.dart';

/// Reads and writes device settings in the `catalogue`-scope `config_entries`
/// table (AD-11). Only `core/store` writes Drift (C-M2).
class PreferencesStore {
  const PreferencesStore(this._db);

  final AppDatabase _db;

  /// The stored value of [key], or `null` when none.
  Future<String?> read(String key) async {
    final row = await (_db.select(
      _db.configEntries,
    )..where((t) => t.key.equals(key))).getSingleOrNull();
    return row?.value;
  }

  Future<void> write(String key, String value) => _db
      .into(_db.configEntries)
      .insertOnConflictUpdate(
        ConfigEntriesCompanion.insert(key: key, value: value),
      );

  Future<void> delete(String key) =>
      (_db.delete(_db.configEntries)..where((t) => t.key.equals(key))).go();
}

final preferencesStoreProvider = Provider<PreferencesStore>(
  (ref) => PreferencesStore(ref.watch(appDatabaseProvider)),
);
