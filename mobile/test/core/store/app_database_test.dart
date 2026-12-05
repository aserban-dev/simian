import 'dart:io';

import 'package:drift/native.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:simian/core/store/app_database.dart';

void main() {
  late AppDatabase db;

  setUp(() => db = AppDatabase(NativeDatabase.memory()));
  tearDown(() => db.close());

  Future<void> seed() async {
    await db
        .into(db.configEntries)
        .insert(ConfigEntriesCompanion.insert(key: 'k', value: 'catalogue'));
    await db
        .into(db.userEntries)
        .insert(UserEntriesCompanion.insert(key: 'k', value: 'user'));
  }

  test('AC-2 clearing the user scope keeps catalogue rows', () async {
    await seed();
    await db.clearScope(StoreScope.user);
    expect(await db.select(db.userEntries).get(), isEmpty);
    expect(await db.select(db.configEntries).get(), hasLength(1));
  });

  test('AC-2 clearing the catalogue scope keeps user rows', () async {
    await seed();
    await db.clearScope(StoreScope.catalogue);
    expect(await db.select(db.configEntries).get(), isEmpty);
    expect(await db.select(db.userEntries).get(), hasLength(1));
  });

  test('AC-2 every table belongs to a scope', () {
    expect(
      db.allTables.map((t) => t.actualTableName).toSet(),
      AppDatabase.tableScopes.keys.toSet(),
    );
  });

  test('AC-2 only core/store defines Drift tables', () {
    final offenders = Directory('lib')
        .listSync(recursive: true)
        .whereType<File>()
        .where((f) => f.path.endsWith('.dart'))
        .where((f) => !f.path.startsWith('lib/core/store/'))
        .where(
          (f) => f.readAsStringSync().contains(RegExp(r'extends\s+Table\b')),
        )
        .map((f) => f.path);
    expect(offenders, isEmpty);
  });
}
